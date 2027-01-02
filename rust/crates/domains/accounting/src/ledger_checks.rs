#![forbid(unsafe_code)]
//! The ledger services' reads and checks, opened to a Book: its integrity checked by every rule at once, its records searched
//! for trouble, its lines queried and paged, one account's statement, the Book as it was known on a day, rows reconciled, and
//! an entry traced to what it is linked to. Everything here reads; nothing posts, corrects or clears.
//!
//! The evidence each check needs is gathered from what the Book already holds: the chart, the journal, the walk of the stamps,
//! the months closed and the reversals that name what they take back. What the Book cannot show is left out, and the check
//! that needed it says so rather than passing.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};

use vimbai_common::Money;
use vimbai_ledger_core::hash_chain::journal_link_order;
use vimbai_ledger_services::financial_diagnostics::classification::FAMILIES;
use vimbai_ledger_services::financial_diagnostics::detection::diagnose as run_detectors;
use vimbai_ledger_services::financial_diagnostics::diagnostic_request::DiagnosticRequest;
use vimbai_ledger_services::financial_diagnostics::diagnostic_result::FamilyOutcome;
use vimbai_ledger_services::financial_integrity::engine::run as run_checks;
use vimbai_ledger_services::financial_integrity::evidence::{ChainEvidence, Evidence, Period};
use vimbai_ledger_services::financial_integrity::reports::limitations::of as limitations_of;
use vimbai_ledger_services::financial_integrity::reports::summary::of as summary_of;
use vimbai_ledger_services::financial_integrity::request::IntegrityRequest;
use vimbai_ledger_services::foundation::ServiceScope;
use vimbai_ledger_services::journal_read::journal_reader::{from_rows, Journal};
use vimbai_ledger_services::ledger_views::account_statement_view::statement as statement_of;
use vimbai_ledger_services::queries::aggregation::exact_totals::by_currency;
use vimbai_ledger_services::queries::filters::Filter;
use vimbai_ledger_services::queries::pagination::cursor::Cursor;
use vimbai_ledger_services::queries::pagination::page::page;
use vimbai_ledger_services::queries::{run as run_query, QueryRequest, Row};
use vimbai_ledger_services::reconciliation::matching::candidate::Row as ReconcileRow;
use vimbai_ledger_services::reconciliation::matching::reconcile as match_rows;
use vimbai_ledger_services::reconciliation::tolerance_policy::TolerancePolicy;
use vimbai_ledger_services::temporal::bitemporal::query::visible;
use vimbai_ledger_services::temporal::bitemporal::subsequent_adjustments::since;
use vimbai_ledger_services::temporal::financial_window::FinancialWindow;
use vimbai_ledger_services::temporal::request::TemporalRequest;
use vimbai_ledger_services::transaction_trace::completeness::of as trace_completeness;
use vimbai_ledger_services::transaction_trace::trace_graph::{trace as walk, Edge, EdgeKind};
use vimbai_store::amounts::wire;
use vimbai_store::read::{field, optional, refused, text};
use vimbai_store::{BookScope, Graph, Records, StoreError, CLOSED_PERIOD};

use crate::ledger_book::{accounts, recorded, verify_journal_snapshot};

/// The most lines one page of a query returns.
const LARGEST_PAGE: usize = 500;

fn service_scope(scope: &BookScope) -> Result<ServiceScope, StoreError> {
    Ok(ServiceScope::of_store(scope)?)
}

fn chart_of<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
) -> Result<BTreeSet<String>, StoreError> {
    Ok(accounts(graph, scope)?
        .iter()
        .map(|account| field(account, "account_number").to_owned())
        .filter(|number| !number.is_empty())
        .collect())
}

fn journal_of(scope: &BookScope, rows: &[Value]) -> Result<Journal, StoreError> {
    Ok(from_rows(&scope.book_id, rows)?)
}

/// Every check's evidence, from what the Book holds.
fn evidence_of<G: Graph + ?Sized>(graph: &G, scope: &BookScope) -> Result<Evidence, StoreError> {
    let rows = recorded(graph, scope)?;
    let journal = journal_of(scope, &rows)?;
    let mut evidence = Evidence::of_journal(
        service_scope(scope)?,
        rows.len() as u64,
        journal,
        chart_of(graph, scope)?,
    );

    let walk = verify_journal_snapshot(rows.clone());
    let problems = walk
        .get("errors")
        .and_then(Value::as_array)
        .map(|errors| errors.iter().map(Value::to_string).collect())
        .unwrap_or_default();
    evidence.chain = Some(ChainEvidence {
        valid: walk.get("valid").and_then(Value::as_bool).unwrap_or(false),
        entries_checked: walk
            .get("entries_checked")
            .and_then(Value::as_u64)
            .unwrap_or(0) as usize,
        problems,
    });

    // the entries the stamps link from the first to the last are the entries there should be
    let links: Vec<(&str, &str)> = rows
        .iter()
        .map(|row| (field(row, "prev_hash"), field(row, "entry_hash")))
        .collect();
    evidence.expected_entries = journal_link_order(links).map(|order| {
        order
            .into_iter()
            .filter(|at| field(&rows[*at], "status") == "posted")
            .map(|at| field(&rows[at], "id").to_owned())
            .collect()
    });

    let closed = Records::new(graph, CLOSED_PERIOD).list(scope, 4000)?;
    evidence.periods = Some(
        closed
            .iter()
            .filter(|row| field(row, "reopened_on").is_empty())
            .filter_map(|row| {
                let month = field(row, "period");
                Some(Period {
                    from: format!("{month}-01"),
                    until: crate::periods::last_day_of(month)?,
                    closed_at: Some(field(row, "created_at").to_owned())
                        .filter(|at| !at.is_empty()),
                })
            })
            .collect(),
    );

    evidence.corrections = Some(
        rows.iter()
            .filter(|row| !field(row, "reverses_entry_id").is_empty())
            .map(|row| {
                (
                    field(row, "id").to_owned(),
                    field(row, "reverses_entry_id").to_owned(),
                )
            })
            .collect(),
    );
    Ok(evidence)
}

/// `GET /ledger/checks`: every integrity check over the Book, each with its outcome, and the grade the Book earned.
pub fn integrity<G: Graph + ?Sized>(graph: &G, scope: &BookScope) -> Result<Value, StoreError> {
    let evidence = evidence_of(graph, scope)?;
    let run_id = format!("{}-{}", scope.book_id, evidence.cut);
    let result = run_checks(
        &IntegrityRequest::everything(&scope.book_id, evidence.cut),
        &evidence,
        &run_id,
    );
    let summary = summary_of(&result);
    let checks: Vec<Value> = result
        .outcomes
        .iter()
        .map(|(check, status)| {
            let mut one = json!({"check": check.word(), "outcome": status.word()});
            match status {
                vimbai_ledger_services::financial_integrity::Status::Fail(problems) => {
                    one["problems"] = json!(problems)
                }
                vimbai_ledger_services::financial_integrity::Status::Indeterminate(why)
                | vimbai_ledger_services::financial_integrity::Status::NotRun(why) => {
                    one["reason"] = json!(why)
                }
                _ => {}
            }
            one
        })
        .collect();
    Ok(json!({
        "grade": format!("{:?}", result.achieved).to_lowercase(),
        "asked": format!("{:?}", result.requested).to_lowercase(),
        "passed": summary.passed,
        "failed": summary.failed,
        "said_nothing": summary.said_nothing,
        "checks": checks,
        "limitations": limitations_of(&result).into_iter().map(|(check, why)| json!({"check": check, "reason": why})).collect::<Vec<_>>(),
        "entries": evidence.journal.posted.len(),
    }))
}

/// `GET /ledger/diagnostics`: what looks wrong in the Book's records, each finding with the records it concerns, and the families
/// that could not look for want of evidence.
pub fn diagnostics<G: Graph + ?Sized>(graph: &G, scope: &BookScope) -> Result<Value, StoreError> {
    let evidence = evidence_of(graph, scope)?;
    let result = run_detectors(
        &DiagnosticRequest {
            families: FAMILIES.to_vec(),
            cut: evidence.cut,
        },
        &evidence,
    );
    let families: Vec<Value> = result
        .families
        .iter()
        .map(|(family, outcome)| match outcome {
            FamilyOutcome::Ran(found) => json!({
                "family": family,
                "ran": true,
                "findings": found.iter().map(|finding| json!({"records": finding.records, "seen": finding.seen})).collect::<Vec<_>>(),
            }),
            FamilyOutcome::Unavailable(why) => json!({"family": family, "ran": false, "reason": why}),
        })
        .collect();
    Ok(json!({"findings": result.findings().len(), "families": families}))
}

fn list_of(payload: &Value, key: &str) -> Option<Vec<String>> {
    payload.get(key).map(|value| match value {
        Value::Array(items) => items
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect(),
        Value::String(one) => one
            .split(',')
            .map(str::trim)
            .filter(|one| !one.is_empty())
            .map(str::to_owned)
            .collect(),
        _ => Vec::new(),
    })
}

fn row_json(row: &Row) -> Value {
    json!({
        "entry": row.entry,
        "line": row.line,
        "date": row.day,
        "account_number": row.account,
        "currency": row.currency,
        "debit": wire(&row.debit),
        "credit": wire(&row.credit),
        "source": row.source,
        "transaction_id": row.transaction,
    })
}

/// `POST /ledger/query`: the posted lines that match the filters given, a page at a time, with their totals in each currency.
pub fn query<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let mut filters = Vec::new();
    for (word, key) in [
        ("account", "accounts"),
        ("currency", "currencies"),
        ("entry", "entries"),
        ("source", "sources"),
        ("transaction", "transactions"),
    ] {
        if let Some(values) = list_of(payload, key) {
            filters.push(
                Filter::of(word, values)
                    .ok_or_else(|| refused(&format!("{key} cannot be used to filter")))?,
            );
        }
    }
    let from = optional(payload, "from");
    let until = optional(payload, "until");
    if from.is_some() || until.is_some() {
        filters.push(Filter::Dates {
            from: from.unwrap_or_default(),
            until: until.unwrap_or_else(|| "9999-12-31".into()),
        });
    }
    let size = payload
        .get("page_size")
        .and_then(Value::as_u64)
        .map_or(100, |size| size as usize);
    if size == 0 || size > LARGEST_PAGE {
        return Err(refused(&format!("page_size is from 1 to {LARGEST_PAGE}")));
    }
    let rows = recorded(graph, scope)?;
    let cut = rows.len() as u64;
    let request = QueryRequest::new(filters);
    let found = run_query(&journal_of(scope, &rows)?, &request, cut);
    let query_key = format!("{:?}", request.filters);
    let after = match payload.get("after") {
        None | Some(Value::Null) => None,
        Some(marker) => {
            let marker: Cursor = Cursor {
                query: text(marker, "query"),
                cut: marker.get("cut").and_then(Value::as_u64).unwrap_or(0),
                after: (
                    text(marker, "date"),
                    text(marker, "entry"),
                    marker.get("line").and_then(Value::as_u64).unwrap_or(0) as u32,
                ),
            };
            if marker.query != query_key {
                return Err(refused(
                    "this page marker is for another query; ask again from the first page",
                ));
            }
            if marker.cut != cut {
                return Err(StoreError::Conflict(
                    "the journal changed since the first page; ask again from the first page"
                        .into(),
                ));
            }
            Some(marker)
        }
    };
    let (taken, next) = page(&found.rows, &query_key, cut, after.as_ref(), size);
    let totals: BTreeMap<String, Value> = by_currency(&found.rows)
        .into_iter()
        .map(|(currency, (debits, credits))| {
            (
                currency,
                json!({"debits": wire(&debits), "credits": wire(&credits)}),
            )
        })
        .collect();
    Ok(json!({
        "lines": taken.iter().map(|row| row_json(row)).collect::<Vec<_>>(),
        "matched": found.rows.len(),
        "totals": totals,
        "next": next.map(|marker| json!({"query": marker.query, "cut": marker.cut, "date": marker.after.0, "entry": marker.after.1, "line": marker.after.2})),
    }))
}

/// `GET /ledger/accounts/{account}/statement`: an account's opening before the window, each line in it with a running balance,
/// and its closing.
pub fn statement<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    account: &str,
    asked: &Value,
) -> Result<Value, StoreError> {
    let from =
        optional(asked, "from").ok_or_else(|| refused("from is required, like 2026-03-01"))?;
    let until = optional(asked, "until")
        .ok_or_else(|| refused("until is required: the first day after the statement"))?;
    if !chart_of(graph, scope)?.contains(account) {
        return Err(StoreError::NotFound);
    }
    let rows = recorded(graph, scope)?;
    let found = statement_of(
        &journal_of(scope, &rows)?,
        account,
        &from,
        &until,
        rows.len() as u64,
    );
    Ok(json!({
        "account_number": account,
        "from": from,
        "until": until,
        "opening": wire(&found.opening),
        "lines": found.lines.iter().map(|(day, entry, amount, running)| json!({
            "date": day, "entry": entry, "amount": wire(amount), "balance": wire(running),
        })).collect::<Vec<_>>(),
        "closing": wire(&found.closing),
    }))
}

/// `GET /ledger/as-known`: the Book's movements in a window as they had been recorded by a moment, each account's net
/// movement, and the entries for the window recorded after that moment.
pub fn as_known<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    asked: &Value,
) -> Result<Value, StoreError> {
    let from =
        optional(asked, "from").ok_or_else(|| refused("from is required, like 2026-03-01"))?;
    let until = optional(asked, "until")
        .ok_or_else(|| refused("until is required: the first day after the window"))?;
    let known_by = optional(asked, "known_by")
        .ok_or_else(|| refused("known_by is required, like 2026-04-30T23:59:59Z"))?;
    let rows = recorded(graph, scope)?;
    let journal = journal_of(scope, &rows)?;
    let window = FinancialWindow {
        from: from.clone(),
        until: until.clone(),
    };
    let request = TemporalRequest {
        effective: window.clone(),
        known_by: known_by.clone(),
    };
    let mut movement: BTreeMap<(String, String), Money> = BTreeMap::new();
    let mut entries = Vec::new();
    for entry in visible(&journal, &request) {
        entries.push(entry.reference.id.clone());
        for line in &entry.lines {
            let held = movement
                .entry((line.account.clone(), line.currency.clone()))
                .or_insert_with(Money::zero);
            *held = held.plus(&line.debit).minus(&line.credit);
        }
    }
    let later: Vec<String> = since(&journal, &window, &known_by)
        .iter()
        .map(|entry| entry.reference.id.clone())
        .collect();
    Ok(json!({
        "from": from,
        "until": until,
        "known_by": known_by,
        "entries": entries,
        "movement": movement.iter().map(|((account, currency), amount)| json!({
            "account_number": account, "currency": currency, "net": wire(amount),
        })).collect::<Vec<_>>(),
        "recorded_later": later,
    }))
}

fn reconcile_rows(value: Option<&Value>, side: &str) -> Result<Vec<ReconcileRow>, StoreError> {
    let Some(Value::Array(items)) = value else {
        return Err(refused(&format!("{side} is a list of rows")));
    };
    items
        .iter()
        .map(|item| {
            let id = text(item, "id");
            if id.is_empty() {
                return Err(refused(&format!("every {side} row needs an id")));
            }
            let amount = Money::parse(&text(item, "amount"))
                .map_err(|_| refused(&format!("{side} row {id} needs an amount, like 12.50")))?;
            Ok(ReconcileRow {
                id,
                source_id: optional(item, "matches"),
                edition: item.get("edition").and_then(Value::as_u64).unwrap_or(1),
                day: text(item, "date"),
                currency: text(item, "currency"),
                amount,
                reference: text(item, "reference"),
            })
        })
        .collect()
}

/// `POST /ledger/reconcile`: two lists of rows, such as a statement and a cash book, matched by id, then reference, then exact
/// amount on the day. A row with two possible partners is left for a person, never matched to the first.
pub fn reconcile(payload: &Value) -> Result<Value, StoreError> {
    let left = reconcile_rows(payload.get("left"), "left")?;
    let right = reconcile_rows(payload.get("right"), "right")?;
    let mut policy = TolerancePolicy::default();
    if let Some(Value::Object(tolerances)) = payload.get("tolerance") {
        for (currency, amount) in tolerances {
            let amount = amount
                .as_str()
                .and_then(|text| Money::parse(text).ok())
                .ok_or_else(|| {
                    refused(&format!(
                        "the tolerance for {currency} is an amount, like \"0.01\""
                    ))
                })?;
            policy.by_currency.insert(currency.clone(), amount);
        }
    }
    let whole = payload
        .get("range_read_whole")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let outcome = match_rows(&left, &right, &policy, whole);
    Ok(json!({
        "matched": outcome.matched.iter().map(|found| json!({"left": found.left.0, "right": found.right.0, "by": found.rule})).collect::<Vec<_>>(),
        "for_a_person": outcome.ambiguous.iter().map(|tie| json!({"row": tie.row, "candidates": tie.candidates, "found_by": tie.found_by})).collect::<Vec<_>>(),
        "unmatched": outcome.unmatched,
        "not_known": outcome.unknown,
    }))
}

/// `GET /ledger/entries/{entry}/trace`: the entries linked to one, by the reversals that name what they take back and by the
/// transaction they share, followed as far as the links go.
pub fn trace<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    entry: &str,
) -> Result<Value, StoreError> {
    let rows = recorded(graph, scope)?;
    if !rows.iter().any(|row| field(row, "id") == entry) {
        return Err(StoreError::NotFound);
    }
    let mut links = Vec::new();
    let mut by_transaction: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for row in &rows {
        let id = field(row, "id");
        let original = field(row, "reverses_entry_id");
        if !original.is_empty() {
            let why = "the reversal names the entry it takes back".to_owned();
            links.push(Edge {
                from: original.to_owned(),
                to: id.to_owned(),
                kind: EdgeKind::Corrected,
                why: why.clone(),
            });
            links.push(Edge {
                from: id.to_owned(),
                to: original.to_owned(),
                kind: EdgeKind::Corrected,
                why,
            });
        }
        let transaction = field(row, "transaction_id");
        if !transaction.is_empty() {
            by_transaction.entry(transaction).or_default().push(id);
        }
    }
    for (transaction, ids) in &by_transaction {
        for one in ids {
            for two in ids.iter().filter(|two| *two != one) {
                links.push(Edge {
                    from: (*one).to_owned(),
                    to: (*two).to_owned(),
                    kind: EdgeKind::Related,
                    why: format!("both carry transaction {transaction}"),
                });
            }
        }
    }
    let follow: BTreeSet<EdgeKind> = [EdgeKind::Corrected, EdgeKind::Related].into();
    let graph_found = walk(&[entry.to_owned()], &follow, 200, &links);
    let mut edges: Vec<&Edge> = graph_found.edges.iter().collect();
    edges.dedup_by(|one, two| one.from == two.from && one.to == two.to);
    Ok(json!({
        "entry": entry,
        "reached": graph_found.nodes,
        "links": edges.iter().map(|edge| json!({"from": edge.from, "to": edge.to, "kind": format!("{:?}", edge.kind).to_lowercase(), "why": edge.why})).collect::<Vec<_>>(),
        "whole": trace_completeness(&graph_found, 0) == vimbai_ledger_services::foundation::completeness::Completeness::Complete,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger_book::{create_account, create_entry};
    use vimbai_store::fake::MemoryGraph;

    fn scope() -> BookScope {
        BookScope::new("u-1", "b-1")
    }

    fn book() -> MemoryGraph {
        let graph = MemoryGraph::default();
        for (number, name, kind) in [("cash", "Cash", "asset"), ("sales", "Sales", "revenue")] {
            create_account(
                &graph,
                &scope(),
                &json!({"account_number": number, "name": name, "account_type": kind}),
            )
            .expect("an account");
        }
        for (day, amount) in [("2026-03-02", "50"), ("2026-03-05", "20")] {
            create_entry(
                &graph,
                &scope(),
                &json!({"entry_date": day, "description": "a sale", "status": "posted", "lines": [
                    {"account_number": "cash", "debit": amount, "credit": "0"},
                    {"account_number": "sales", "debit": "0", "credit": amount},
                ]}),
            )
            .expect("a posting");
        }
        graph
    }

    #[test]
    fn a_sound_book_passes_the_checks_it_has_evidence_for_and_finds_nothing_wrong() {
        let graph = book();
        let checked = integrity(&graph, &scope()).expect("checks");
        assert_eq!(checked["failed"], 0, "{checked:#}");
        let outcome = |name: &str| {
            checked["checks"]
                .as_array()
                .unwrap()
                .iter()
                .find(|one| one["check"] == name)
                .unwrap()["outcome"]
                .clone()
        };
        assert_eq!(outcome("journal_balance"), "pass");
        assert_eq!(outcome("trial_balance"), "pass");
        assert_eq!(outcome("hash_integrity"), "pass");
        assert_eq!(outcome("record_completeness"), "pass");
        let found = diagnostics(&graph, &scope()).expect("diagnostics");
        assert_eq!(found["findings"], 0, "{found:#}");
    }

    #[test]
    fn a_query_pages_and_totals_and_a_statement_carries_its_opening() {
        let graph = book();
        let first = query(
            &graph,
            &scope(),
            &json!({"accounts": ["cash"], "page_size": 1}),
        )
        .expect("a page");
        assert_eq!(first["matched"], 2);
        assert_eq!(first["lines"].as_array().unwrap().len(), 1);
        let second = query(
            &graph,
            &scope(),
            &json!({"accounts": ["cash"], "page_size": 1, "after": first["next"]}),
        )
        .expect("a page");
        assert_eq!(second["lines"][0]["date"], "2026-03-05");
        assert!(second["next"].is_null());
        let found = statement(
            &graph,
            &scope(),
            "cash",
            &json!({"from": "2026-03-03", "until": "2026-04-01"}),
        )
        .expect("a statement");
        assert_eq!(
            Money::parse(found["opening"].as_str().unwrap()).unwrap(),
            Money::parse("50").unwrap()
        );
        assert_eq!(
            Money::parse(found["closing"].as_str().unwrap()).unwrap(),
            Money::parse("70").unwrap()
        );
        assert_eq!(
            statement(
                &graph,
                &scope(),
                "nowhere",
                &json!({"from": "2026-03-01", "until": "2026-04-01"})
            ),
            Err(StoreError::NotFound)
        );
    }

    #[test]
    fn rows_with_two_possible_partners_are_left_for_a_person() {
        let found = reconcile(&json!({
            "left": [{"id": "book-1", "date": "2026-03-02", "currency": "USD", "amount": "20", "reference": "R7"}],
            "right": [
                {"id": "bank-1", "date": "2026-03-02", "currency": "USD", "amount": "20", "reference": "R7"},
                {"id": "bank-2", "date": "2026-03-02", "currency": "USD", "amount": "20", "reference": "R7"}
            ]
        }))
        .expect("a reconciliation");
        assert!(found["matched"].as_array().unwrap().is_empty());
        assert_eq!(
            found["for_a_person"][0]["candidates"],
            json!(["bank-1", "bank-2"])
        );
    }
}
