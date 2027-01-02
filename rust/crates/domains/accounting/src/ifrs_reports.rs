#![forbid(unsafe_code)]
//! ifrs-reporting-service, on the store.
//!
//! IFRS reports with their figures and disclosure notes. A report carries the standard it is filed
//! under, its period, the payload, a status, and an index of the notes written against it.
//!
//! The rules, as shipped:
//!
//! * a report is one of five kinds: balance sheet, income statement, cash flow, equity changes, notes,
//! * adding a note also appends its number and title to the report's own disclosure index, so the report
//!   carries its notes without a second query,
//! * a report is approved from draft or reviewed only, and any other state is refused,
//! * listing notes for a report that does not exist answers an empty list rather than a refusal, while
//!   reading that report does refuse.
//!
//! Not the IFRS calculators: revenue recognition, share-based payment and financial instruments are
//! arithmetic and live in their own crates. This is the paperwork around them.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};

use vimbai_common::Money;
use vimbai_store::amounts::wire;
use vimbai_store::read::{field, optional, text};
use vimbai_store::{
    created_record, BookScope, Graph, Records, StoreError, DISCLOSURE_NOTE, IFRS_REPORT,
};

/// The report kinds accepted.
pub const TYPES: [&str; 5] = [
    "balance_sheet",
    "income_statement",
    "cash_flow",
    "equity_changes",
    "notes",
];

/// `/reports`.
pub fn create_report<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let kind = text(payload, "report_type");
    if !TYPES.contains(&kind.as_str()) {
        return Err(StoreError::Invalid(format!(
            "Invalid report type. Must be one of {:?}",
            TYPES
        )));
    }
    Records::new(graph, IFRS_REPORT).create(
        scope,
        &json!({
            "report_type": kind,
            "ifrs_standard": text(payload, "ifrs_standard"),
            "period": text(payload, "period"),
            "reporting_date": text(payload, "reporting_date"),
            "data": payload.get("data").cloned().unwrap_or_else(|| json!({})),
            "disclosures": [],
            "status": "draft",
            "approved_by": "",
        }),
    )
}

/// What a report line says when its account has no mapping under the selected policy.
pub const NEEDS_MAPPING: &str = "This line needs a mapping under the selected policy";

/// A report prepared from the ledger rather than from figures someone typed.
///
/// Each line adds up the posted lines of the accounts the Book maps to it, as at the reporting date, in the Book's own
/// money, and keeps the ids of the entries behind it. An account with postings and no mapping is listed as unmapped, and
/// such a report cannot be approved. The report pins the edition of every policy in force on the reporting date and a
/// digest of the mappings it used, so a later policy or mapping leaves it as it was and makes the next report a new
/// revision. When a presentation currency and rate are given, each line is also shown translated; the translation is only
/// a reading, and the line still names the same functional entries.
pub fn prepare_report<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let kind = text(payload, "report_type");
    if !TYPES.contains(&kind.as_str()) {
        return Err(StoreError::Invalid(format!(
            "Invalid report type. Must be one of {:?}",
            TYPES
        )));
    }
    let reporting_date = text(payload, "reporting_date");
    if reporting_date.is_empty() {
        return Err(StoreError::Invalid(
            "A report needs its reporting date.".into(),
        ));
    }
    let standard_type = optional(payload, "standard_type").unwrap_or_else(|| "ifrs".into());
    let organization_id = text(payload, "organization_id");
    let rate = match optional(payload, "presentation_currency") {
        None => None,
        Some(currency) => {
            let rate = Money::parse(&text(payload, "translation_rate")).map_err(|_| {
                StoreError::Invalid("A translated report needs its translation rate.".into())
            })?;
            Some((currency.to_uppercase(), rate))
        }
    };

    let mappings: BTreeMap<String, String> =
        crate::standards::account_mappings(graph, scope, &standard_type)?
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .filter(|row| !field(row, "mapped_to").is_empty())
            .map(|row| {
                (
                    field(row, "account_code").to_owned(),
                    field(row, "mapped_to").to_owned(),
                )
            })
            .collect();
    let mut grouped: BTreeMap<String, (Money, BTreeSet<String>, BTreeSet<String>)> =
        BTreeMap::new();
    let mut unmapped: BTreeSet<String> = BTreeSet::new();
    for (account, entry, debit, credit) in
        crate::ledger_book::posted_lines_through(graph, scope, &reporting_date)?
    {
        match mappings.get(&account) {
            Some(line) => {
                let slot = grouped
                    .entry(line.clone())
                    .or_insert_with(|| (Money::zero(), BTreeSet::new(), BTreeSet::new()));
                slot.0 = slot.0.plus(&debit).minus(&credit);
                slot.1.insert(account);
                slot.2.insert(entry);
            }
            None => {
                unmapped.insert(account);
            }
        }
    }
    let lines: Vec<Value> = grouped
        .into_iter()
        .map(|(line, (amount, accounts, entries))| {
            let mut row = json!({"line": line, "functional_amount": wire(&amount), "accounts": accounts, "entries": entries});
            if let Some((_, rate)) = &rate {
                row["presented_amount"] = wire(&amount.times(rate).round_half_up(2));
            }
            row
        })
        .collect();
    let unmapped: Vec<Value> = unmapped
        .into_iter()
        .map(|account| json!({"account": account, "message": NEEDS_MAPPING}))
        .collect();
    let mapping_digest: Vec<String> = mappings
        .iter()
        .map(|(account, line)| format!("{account}={line}"))
        .collect();
    let policies: Vec<Value> = crate::standards::policies_in_force(graph, scope, &organization_id, &standard_type, &reporting_date)?
        .iter()
        .map(|row| json!({"policy_area": field(row, "policy_area"), "policy_id": field(row, "id"), "version": row.get("version").cloned().unwrap_or(json!(1))}))
        .collect();

    let reports = Records::new(graph, IFRS_REPORT);
    let earlier: Vec<Value> = reports
        .all_or_page(scope, 1000)?
        .into_iter()
        .filter(|row| {
            row.get("prepared").and_then(Value::as_bool) == Some(true)
                && field(row, "report_type") == kind
                && field(row, "standard_type") == standard_type
                && field(row, "reporting_date") == reporting_date
        })
        .collect();
    let latest = earlier
        .iter()
        .max_by_key(|row| row.get("revision").and_then(Value::as_u64).unwrap_or(0));
    let revision = latest
        .and_then(|row| row.get("revision").and_then(Value::as_u64))
        .unwrap_or(0)
        + 1;
    let body = json!({
        "report_type": kind,
        "ifrs_standard": text(payload, "ifrs_standard"),
        "standard_type": standard_type,
        "organization_id": organization_id,
        "period": text(payload, "period"),
        "reporting_date": reporting_date,
        "data": {"lines": lines},
        "unmapped_accounts": unmapped,
        "policies": policies,
        "mapping_digest": mapping_digest.join(";"),
        "functional_currency": crate::standards::reporting_currency(graph, scope)?,
        "presentation_currency": rate.as_ref().map(|(currency, _)| currency.clone()),
        "translation_rate": rate.as_ref().map(|(_, rate)| wire(rate)),
        "revision": revision,
        "supersedes": latest.map(|row| field(row, "id").to_owned()),
        "prepared": true,
        "disclosures": [],
        "status": "draft",
        "approved_by": "",
    });
    reports.create(scope, &body)
}

/// The entries behind one line of a prepared report, with its functional and presented amounts.
pub fn drill_back<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    report_id: &str,
    line: &str,
) -> Result<Value, StoreError> {
    let report = Records::new(graph, IFRS_REPORT).get(scope, report_id)?;
    report["data"]["lines"]
        .as_array()
        .and_then(|lines| lines.iter().find(|row| field(row, "line") == line))
        .map(|row| {
            json!({
                "report_id": report_id,
                "line": line,
                "functional_amount": row["functional_amount"],
                "functional_currency": report["functional_currency"],
                "presented_amount": row.get("presented_amount").cloned().unwrap_or(Value::Null),
                "presentation_currency": report["presentation_currency"],
                "entries": row["entries"],
            })
        })
        .ok_or(StoreError::NotFound)
}

/// What an export says about requirement coverage until a checked fixture has validated the requirements a profile claims.
pub const COVERAGE_NOT_VALIDATED: &str = "not validated by a checked fixture";

/// The published export of a prepared report: the framework, the policy editions and mappings it used, what it left out,
/// the compliance results it is filed with, and whether, by whom and at which revision it was approved.
///
/// The compliance results are those of one named run (`run_id`, or the latest run for the report's standard); each
/// result keeps its own status, and results a person supplied are counted as attested, not verified. Coverage is stated as
/// not validated: no catalogue entry is presented as supported until a checked fixture shows it.
pub fn export_report<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    report_id: &str,
    query: &Value,
) -> Result<Value, StoreError> {
    let report = Records::new(graph, IFRS_REPORT).get(scope, report_id)?;
    if report.get("prepared").and_then(Value::as_bool) != Some(true) {
        return Err(StoreError::Invalid(
            "Only a report prepared from the ledger can be exported.".into(),
        ));
    }
    let standard_type = field(&report, "standard_type").to_owned();
    let checks: Vec<Value> =
        crate::standards::compliance_history(graph, scope, field(&report, "organization_id"))?
            .as_array()
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter(|row| field(row, "standard_type") == standard_type)
            .collect();
    let run_id = optional(query, "run_id").or_else(|| {
        checks
            .iter()
            .max_by(|one, two| field(one, "check_date").cmp(field(two, "check_date")))
            .map(|row| field(row, "run_id").to_owned())
    });
    let compliance = run_id.map(|run_id| {
        let run: Vec<&Value> = checks.iter().filter(|row| field(row, "run_id") == run_id).collect();
        let count = |status: &str| run.iter().filter(|row| field(row, "status") == status).count();
        json!({
            "run_id": run_id,
            "evidence_digest": run.first().map(|row| field(row, "evidence_digest")).unwrap_or_default(),
            "pass": count("pass"),
            "fail": count("fail"),
            "warning": count("warning"),
            "not_assessed": count("not_assessed"),
            "not_applicable": count("not_applicable"),
            "attested": run.iter().filter(|row| field(row, "evidence") == "attested").count(),
        })
    });
    let approved = field(&report, "status") == "approved";
    Ok(json!({
        "report_id": report_id,
        "revision": report["revision"],
        "framework": {"standard_type": standard_type, "ifrs_standard": report["ifrs_standard"]},
        "reporting_date": report["reporting_date"],
        "policies": report["policies"],
        "mapping_digest": report["mapping_digest"],
        "functional_currency": report["functional_currency"],
        "presentation_currency": report["presentation_currency"],
        "lines": report["data"]["lines"],
        "exclusions": report["unmapped_accounts"],
        "compliance": compliance.unwrap_or(Value::Null),
        "coverage": COVERAGE_NOT_VALIDATED,
        "approved": approved,
        "approved_by": if approved { report["approved_by"].clone() } else { Value::Null },
        "approved_revision": report.get("approved_revision").cloned().unwrap_or(Value::Null),
    }))
}

/// `/reports` listing, filtered as asked.
pub fn list_reports<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    query: &Value,
) -> Result<Value, StoreError> {
    let kind = optional(query, "report_type");
    let standard = optional(query, "ifrs_standard");
    let status = optional(query, "status");
    let rows = Records::new(graph, IFRS_REPORT).all_or_page(scope, 1000)?;
    let kept: Vec<Value> = rows
        .into_iter()
        .filter(|row| {
            kind.as_deref()
                .map(|want| row.get("report_type").and_then(Value::as_str) == Some(want))
                .unwrap_or(true)
                && standard
                    .as_deref()
                    .map(|want| row.get("ifrs_standard").and_then(Value::as_str) == Some(want))
                    .unwrap_or(true)
                && status
                    .as_deref()
                    .map(|want| row.get("status").and_then(Value::as_str) == Some(want))
                    .unwrap_or(true)
        })
        .collect();
    Ok(Value::Array(kept))
}

/// `/reports/{id}`.
pub fn get_report<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    report_id: &str,
) -> Result<Value, StoreError> {
    Records::new(graph, IFRS_REPORT).get(scope, report_id)
}

/// `/reports/{id}/notes`.
pub fn add_note<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    report_id: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    let reports = Records::new(graph, IFRS_REPORT);
    // reading the report first, so a note cannot be written against one that is not there
    let report = reports.get(scope, report_id)?;

    let note_number = payload
        .get("note_number")
        .and_then(Value::as_i64)
        .unwrap_or_default();
    let title = text(payload, "title");

    let note = Records::new(graph, DISCLOSURE_NOTE).create(
        scope,
        &json!({
            "report_id": report_id,
            "note_number": note_number,
            "title": title,
            "content": text(payload, "content"),
            "ifrs_reference": text(payload, "ifrs_reference"),
        }),
    )?;

    // the report carries the index of its own notes
    let mut disclosures = report
        .get("disclosures")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    disclosures.push(json!({"note_number": note_number, "title": title}));
    reports.update(scope, report_id, &json!({"disclosures": disclosures}))?;

    Ok(created_record(&note))
}

/// `/reports/{id}/notes` listing: an unknown report answers empty rather than refusing.
pub fn list_notes<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    report_id: &str,
) -> Result<Value, StoreError> {
    let rows = Records::new(graph, DISCLOSURE_NOTE).all_or_page(scope, 1000)?;
    let mut kept: Vec<Value> = rows
        .into_iter()
        .filter(|row| row.get("report_id").and_then(Value::as_str) == Some(report_id))
        .collect();
    kept.sort_by_key(|row| {
        row.get("note_number")
            .and_then(Value::as_i64)
            .unwrap_or_default()
    });
    Ok(Value::Array(kept))
}

/// `/reports/{id}/approve`.
pub fn approve_report<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    report_id: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    let reports = Records::new(graph, IFRS_REPORT);
    let report = reports.get(scope, report_id)?;
    let status = report
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("draft");
    if status != "draft" && status != "reviewed" {
        return Err(StoreError::Invalid(format!(
            "Report cannot be approved from {status} state"
        )));
    }
    let approved_by = text(payload, "approved_by");
    let unmapped = report
        .get("unmapped_accounts")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    if unmapped > 0 {
        return Err(StoreError::Invalid(format!(
            "{unmapped} accounts need a mapping under the selected policy before this report can be approved"
        )));
    }
    let revision = report.get("revision").and_then(Value::as_u64);
    if revision.is_some() {
        if approved_by.is_empty() {
            return Err(StoreError::Invalid(
                "An approval names its reviewer.".into(),
            ));
        }
        if let Some(asked) = payload.get("revision").and_then(Value::as_u64) {
            if Some(asked) != revision {
                return Err(StoreError::Invalid(format!(
                    "Revision {asked} was reviewed, but this report is revision {}",
                    revision.unwrap_or_default()
                )));
            }
        }
    }
    reports.update(
        scope,
        report_id,
        &json!({"status": "approved", "approved_by": approved_by, "approved_revision": revision}),
    )?;
    Ok(json!({
        "report_id": report_id,
        "status": "approved",
        "approved_by": approved_by,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_store::fake::FakeGraph;

    fn scope() -> BookScope {
        BookScope::new("user-1", "book-1")
    }

    fn report(id: &str, status: &str, disclosures: Value) -> Value {
        json!({"id": id, "report_type": "balance_sheet", "ifrs_standard": "IAS1",
               "period": "2026-03", "status": status, "disclosures": disclosures})
    }

    #[test]
    fn only_the_five_report_kinds_are_accepted() {
        for kind in TYPES {
            let graph = FakeGraph::returning(vec![json!({"id": "r-1"})]);
            create_report(
                &graph,
                &scope(),
                &json!({"report_type": kind, "ifrs_standard": "IAS1", "period": "2026-03",
                        "reporting_date": "2026-03-31"}),
            )
            .expect("accepted");
        }
        let graph = FakeGraph::returning(vec![json!({"id": "r-1"})]);
        assert!(matches!(
            create_report(
                &graph,
                &scope(),
                &json!({"report_type": "trial_balance", "ifrs_standard": "IAS1",
                        "period": "2026-03", "reporting_date": "2026-03-31"})
            ),
            Err(StoreError::Invalid(_))
        ));
    }

    #[test]
    fn a_new_report_is_a_draft_with_an_empty_disclosure_index() {
        let graph = FakeGraph::returning(vec![json!({"id": "r-1"})]);
        create_report(
            &graph,
            &scope(),
            &json!({"report_type": "notes", "ifrs_standard": "IFRS15", "period": "2026",
                    "reporting_date": "2026-12-31", "data": {"revenue": "100.55"}}),
        )
        .expect("created");
        let (_, params) = graph.last();
        assert_eq!(params["props"]["status"], json!("draft"));
        assert_eq!(params["props"]["disclosures"], json!([]));
        // the payload is kept as given, exact strings included
        assert_eq!(params["props"]["data"]["revenue"], json!("100.55"));
    }

    #[test]
    fn a_note_also_lands_in_the_reports_own_index() {
        let graph = FakeGraph::queue(vec![
            vec![report(
                "r-1",
                "draft",
                json!([{"note_number": 1, "title": "Basis"}]),
            )],
            vec![json!({"id": "n-2"})],
            vec![json!({"id": "r-1"})],
        ]);
        let note = add_note(
            &graph,
            &scope(),
            "r-1",
            &json!({"note_number": 2, "title": "Revenue", "content": "Recognised on delivery",
                    "ifrs_reference": "IFRS15"}),
        )
        .expect("added");
        assert_eq!(note["id"], json!("n-2"));
        let (_, patch) = graph.statement(2);
        let index = patch["patch"]["disclosures"].as_array().expect("index");
        assert_eq!(index.len(), 2);
        assert_eq!(index[1]["note_number"], json!(2));
        assert_eq!(index[1]["title"], json!("Revenue"));
    }

    #[test]
    fn a_note_against_a_report_that_is_not_there_is_refused() {
        let graph = FakeGraph::queue(vec![vec![]]);
        assert!(matches!(
            add_note(
                &graph,
                &scope(),
                "gone",
                &json!({"note_number": 1, "title": "x"})
            ),
            Err(StoreError::NotFound)
        ));
    }

    #[test]
    fn listing_notes_for_an_unknown_report_is_an_empty_list() {
        let graph = FakeGraph::returning(vec![
            json!({"report_id": "r-1", "note_number": 2}),
            json!({"report_id": "r-1", "note_number": 1}),
        ]);
        let empty = list_notes(&graph, &scope(), "gone").expect("listed");
        assert_eq!(empty, json!([]));
        let ordered = list_notes(&graph, &scope(), "r-1").expect("listed");
        assert_eq!(ordered[0]["note_number"], json!(1));
    }

    #[test]
    fn a_report_is_approved_from_draft_or_reviewed_only() {
        for state in ["draft", "reviewed"] {
            let graph = FakeGraph::queue(vec![
                vec![report("r-1", state, json!([]))],
                vec![report("r-1", "approved", json!([]))],
            ]);
            let answer =
                approve_report(&graph, &scope(), "r-1", &json!({"approved_by": "auditor"}))
                    .expect("approved");
            assert_eq!(answer["status"], json!("approved"));
            assert_eq!(answer["approved_by"], json!("auditor"));
        }
        for state in ["approved", "published"] {
            let graph = FakeGraph::queue(vec![vec![report("r-1", state, json!([]))]]);
            assert!(matches!(
                approve_report(&graph, &scope(), "r-1", &json!({"approved_by": "auditor"})),
                Err(StoreError::Invalid(_))
            ));
        }
    }

    mod prepared {
        use super::super::*;
        use crate::standards::{add_account_mapping, create_policy};
        use vimbai_store::fake::MemoryGraph;

        fn book() -> (MemoryGraph, BookScope) {
            let graph = MemoryGraph::new();
            let scope = BookScope::new("user-1", "book-1");
            crate::chart::seed_opening_chart(&graph, &scope, "business").expect("a chart");
            (graph, scope)
        }

        fn post(
            graph: &MemoryGraph,
            scope: &BookScope,
            date: &str,
            reference: &str,
            debit: &str,
            credit: &str,
            amount: &str,
        ) -> String {
            let entry = crate::ledger_book::create_entry(
                graph,
                scope,
                &json!({"entry_date": date, "description": reference, "reference_number": reference,
                        "source_module": "Manual", "status": "posted", "created_at": format!("{date}T09:00:00"),
                        "lines": [{"account_number": debit, "debit": amount, "credit": "0.00"},
                                  {"account_number": credit, "debit": "0.00", "credit": amount}]}),
            )
            .expect("posted");
            field(&entry, "id").to_owned()
        }

        fn map(graph: &MemoryGraph, scope: &BookScope, account: &str, line: &str) {
            add_account_mapping(
                graph,
                scope,
                "ifrs",
                &json!({"account_code": account, "mapped_to": line}),
            )
            .expect("mapped");
        }

        fn policy(graph: &MemoryGraph, scope: &BookScope, title: &str, from: &str) {
            create_policy(graph, scope, "org-1", &json!({"standard_type": "ifrs", "policy_area": "revenue", "policy_title": title, "effective_date": from}))
                .expect("policy");
        }

        fn prepare(graph: &MemoryGraph, scope: &BookScope, extra: Value) -> Value {
            let mut payload = json!({"report_type": "balance_sheet", "ifrs_standard": "IAS1", "organization_id": "org-1",
                                     "period": "2026", "reporting_date": "2026-12-31"});
            if let (Some(into), Some(more)) = (payload.as_object_mut(), extra.as_object()) {
                into.extend(more.clone());
            }
            prepare_report(graph, scope, &payload).expect("prepared")
        }

        fn line<'a>(report: &'a Value, name: &str) -> &'a Value {
            report["data"]["lines"]
                .as_array()
                .and_then(|lines| lines.iter().find(|row| row["line"] == name))
                .expect("the line")
        }

        #[test]
        fn unmapped_accounts_are_visible_and_block_approval() {
            let (graph, scope) = book();
            post(
                &graph,
                &scope,
                "2026-03-01",
                "S-1",
                "1000",
                "4000",
                "150.00",
            );
            post(&graph, &scope, "2026-03-02", "C-1", "5000", "1000", "40.00");
            map(&graph, &scope, "1000", "Cash and cash equivalents");
            map(&graph, &scope, "4000", "Revenue");
            let report = prepare(&graph, &scope, json!({}));
            assert_eq!(
                report["unmapped_accounts"],
                json!([{"account": "5000", "message": NEEDS_MAPPING}])
            );
            let refused = approve_report(
                &graph,
                &scope,
                field(&report, "id"),
                &json!({"approved_by": "reviewer-1"}),
            );
            assert!(matches!(refused, Err(StoreError::Invalid(_))));

            map(&graph, &scope, "5000", "Cost of sales");
            let complete = prepare(&graph, &scope, json!({}));
            assert_eq!(complete["revision"], json!(2));
            assert!(approve_report(
                &graph,
                &scope,
                field(&complete, "id"),
                &json!({"approved_by": "reviewer-1", "revision": 1})
            )
            .is_err());
            let approved = approve_report(
                &graph,
                &scope,
                field(&complete, "id"),
                &json!({"approved_by": "reviewer-1", "revision": 2}),
            )
            .expect("approved");
            assert_eq!(approved["status"], json!("approved"));
        }

        #[test]
        fn replacing_a_policy_keeps_the_previous_approved_report_reproducible() {
            let (graph, scope) = book();
            post(
                &graph,
                &scope,
                "2026-03-01",
                "S-1",
                "1000",
                "4000",
                "150.00",
            );
            map(&graph, &scope, "1000", "Cash");
            map(&graph, &scope, "4000", "Revenue");
            policy(&graph, &scope, "Five step model", "2026-01-01");
            let first = prepare(&graph, &scope, json!({}));
            approve_report(
                &graph,
                &scope,
                field(&first, "id"),
                &json!({"approved_by": "reviewer-1"}),
            )
            .expect("approved");
            let before = get_report(&graph, &scope, field(&first, "id")).expect("read");

            policy(&graph, &scope, "Five step model, revised", "2027-01-01");
            post(&graph, &scope, "2027-02-01", "S-2", "1000", "4000", "60.00");
            let after = get_report(&graph, &scope, field(&first, "id")).expect("read again");
            assert_eq!(before["data"], after["data"]);
            assert_eq!(after["policies"][0]["version"], json!(1));
            assert_eq!(
                line(&after, "Revenue")["functional_amount"],
                line(&before, "Revenue")["functional_amount"]
            );

            let next_year = prepare(
                &graph,
                &scope,
                json!({"period": "2027", "reporting_date": "2027-12-31"}),
            );
            assert_eq!(next_year["policies"][0]["version"], json!(2));
            let same_date_again = prepare(&graph, &scope, json!({}));
            assert_eq!(same_date_again["policies"][0]["version"], json!(1));
            assert_eq!(
                line(&same_date_again, "Revenue")["functional_amount"],
                line(&before, "Revenue")["functional_amount"]
            );
        }

        #[test]
        fn an_export_names_its_framework_results_and_approval() {
            let (graph, scope) = book();
            post(
                &graph,
                &scope,
                "2026-03-01",
                "S-1",
                "1000",
                "4000",
                "150.00",
            );
            map(&graph, &scope, "1000", "Cash");
            map(&graph, &scope, "4000", "Revenue");
            policy(&graph, &scope, "Five step model", "2026-01-01");
            crate::standards::run_compliance_check(
                &graph,
                &scope,
                "org-1",
                &json!({"standard_type": "ifrs", "check_date": "2027-01-10"}),
            )
            .expect("a run");
            let report = prepare(&graph, &scope, json!({}));
            let draft =
                export_report(&graph, &scope, field(&report, "id"), &json!({})).expect("exported");
            assert_eq!(
                (draft["approved"].clone(), draft["approved_by"].clone()),
                (json!(false), Value::Null)
            );
            assert_eq!(draft["coverage"], json!(COVERAGE_NOT_VALIDATED));
            assert_eq!(draft["compliance"]["pass"], json!(0));
            assert!(draft["compliance"]["not_assessed"].as_u64().unwrap_or(0) > 0);
            approve_report(
                &graph,
                &scope,
                field(&report, "id"),
                &json!({"approved_by": "reviewer-1", "revision": 1}),
            )
            .expect("approved");
            let approved =
                export_report(&graph, &scope, field(&report, "id"), &json!({})).expect("exported");
            assert_eq!(
                (
                    approved["approved_by"].clone(),
                    approved["approved_revision"].clone()
                ),
                (json!("reviewer-1"), json!(1))
            );
            assert_eq!(approved["framework"]["standard_type"], json!("ifrs"));
            assert_eq!(approved["policies"][0]["version"], json!(1));

            let typed_in = create_report(
                &graph,
                &scope,
                &json!({"report_type": "balance_sheet", "ifrs_standard": "IAS1", "period": "2026"}),
            )
            .expect("a typed-in report");
            assert!(export_report(&graph, &scope, field(&typed_in, "id"), &json!({})).is_err());
        }

        #[test]
        fn translated_report_drills_back_to_the_same_functional_postings() {
            let (graph, scope) = book();
            let sale = post(
                &graph,
                &scope,
                "2026-03-01",
                "S-1",
                "1000",
                "4000",
                "150.00",
            );
            map(&graph, &scope, "1000", "Cash");
            map(&graph, &scope, "4000", "Revenue");
            let functional = prepare(&graph, &scope, json!({}));
            let translated = prepare(
                &graph,
                &scope,
                json!({"presentation_currency": "zar", "translation_rate": "18.5"}),
            );
            let plain =
                drill_back(&graph, &scope, field(&functional, "id"), "Cash").expect("drill back");
            let shown =
                drill_back(&graph, &scope, field(&translated, "id"), "Cash").expect("drill back");
            assert_eq!(plain["entries"], json!([sale]));
            assert_eq!(shown["entries"], plain["entries"]);
            assert_eq!(shown["functional_amount"], plain["functional_amount"]);
            assert_eq!(shown["presentation_currency"], json!("ZAR"));
            assert_eq!(
                Money::parse(shown["presented_amount"].as_str().unwrap_or_default()).ok(),
                Money::parse("2775").ok()
            );
            assert!(drill_back(&graph, &scope, field(&functional, "id"), "Goodwill").is_err());
        }
    }
}
