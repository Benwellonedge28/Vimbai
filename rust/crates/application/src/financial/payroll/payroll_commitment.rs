//! Put an approved pay run into the books, once.
//!
//! Payroll owns the run and Accounting owns the journal, and neither calls the other. This takes the run from one, gives
//! its totals to the other, and writes the journal's name back on the run.
//!
//! It may stop anywhere and be asked again. The run says it is being posted before the journal is written, the journal is
//! refused a second time under the same reference, and a run found half posted is matched with the entry it already has.

use serde_json::{json, Value};
use vimbai_service_accounting::payroll as books;
use vimbai_service_payroll::payroll_runs::revision;
use vimbai_store::read::{field, refused, text};
use vimbai_store::{BookScope, Graph, StoreError};

/// The accounts a person may name for the posting. The Book's chart decides when they do not.
const ACCOUNTS: [&str; 4] = [
    "wages_account",
    "contributions_account",
    "deductions_account",
    "net_account",
];

/// `POST /pay-runs/{id}/post`: the approved run as one journal entry, dated on the last day of its month.
pub fn commit(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    run_id: &str,
    payload: &Value,
    now: f64,
) -> Result<Value, StoreError> {
    let run = revision::begin_posting(graph, scope, run_id, now)?;
    if field(&run, "status") == "posted" {
        return Ok(run);
    }
    let asked = posting(&run, payload);
    match in_the_books(graph, scope, &asked) {
        Ok(entry_id) => revision::posted(graph, scope, &run, &entry_id, now),
        Err(error) => {
            // an entry nobody has recorded yet may be this run's own, so the run stays as it is and is finished by the
            // next attempt. Otherwise nothing of it is in the books and it can be changed or cancelled
            let reference = field(&run, "reference");
            let unfinished = books::entry_for(graph, scope, reference)?.is_some()
                && recorded(graph, scope, &asked)?.is_none();
            if !unfinished {
                revision::posting_refused(graph, scope, &run, now)?;
            }
            Err(error)
        }
    }
}

/// The run's totals in the words the payroll journal uses.
fn posting(run: &Value, payload: &Value) -> Value {
    let totals = &run["totals"];
    let held = &totals["held_for"];
    let mut asked = json!({
        "period": run["period"],
        "reference": run["reference"],
        "gross": totals["gross"],
        "paye": held["income_tax"],
        "nassa": held["social_security"],
        "pension": held["pension"],
        "medical_aid": held["medical_aid"],
        "other_deductions": held["other"],
        "employer_contributions": totals["employer"],
        "created_at": payload["created_at"],
        // a run worked out before the Book changed its money is posted in the money its payslips are in
        "recorded_in": run["currency"],
    });
    for account in ACCOUNTS {
        let named = text(payload, account);
        if !named.is_empty() {
            asked[account] = json!(named);
        }
    }
    asked
}

/// What the books recorded for this month under this reference.
fn recorded(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    asked: &Value,
) -> Result<Option<Value>, StoreError> {
    let runs = books::recorded_runs(graph, scope, &json!({"period": asked["period"]}))?;
    Ok(runs
        .into_iter()
        .find(|row| row["reference_number"] == asked["reference"]))
}

/// The entry this posting made, now or in an attempt that stopped before it could say so.
fn in_the_books(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    asked: &Value,
) -> Result<String, StoreError> {
    let entry_id = match recorded(graph, scope, asked)? {
        None => field(&books::post_run(graph, scope, asked)?, "journal_entry_id").to_string(),
        Some(row) => {
            let same = [
                ("gross", "gross_wages"),
                ("paye", "paye"),
                ("nassa", "nassa"),
                ("pension", "pension"),
                ("medical_aid", "medical_aid"),
                ("other_deductions", "other_deductions"),
                ("employer_contributions", "employer_contributions"),
            ]
            .iter()
            .all(|(ours, theirs)| asked[*ours] == row[*theirs]);
            if !same {
                return Err(refused(&format!(
                    "The books already have a payroll called {} with other figures. Cancel this run and open it under another reference.",
                    field(asked, "reference")
                )));
            }
            field(&row, "journal_entry_id").to_string()
        }
    };
    Ok(entry_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_service_payroll::payroll_runs::registry;
    use vimbai_store::{fake::MemoryGraph, Records, JOURNAL_ENTRY};

    const NOW: f64 = 1_798_000_000.0;

    /// A business Book with an approved run for one person: 1000 earned, 200 tax, 45 social security, 45 from the employer.
    fn approved() -> (MemoryGraph, BookScope, String) {
        let graph = MemoryGraph::new();
        let scope = BookScope::new("user-1", "book-1");
        vimbai_service_accounting::chart::seed_opening_chart(&graph, &scope, "business")
            .expect("a chart");
        let run = registry::open(
            &graph,
            &scope,
            "USD",
            &json!({"period": "2026-11", "reference": "PAY 1", "people": [{"name": "Rudo", "items": [
                {"name": "Salary", "effect": "earning", "amount": "1000.00"},
                {"name": "Tax", "effect": "deduction", "held_for": "income_tax", "percent": "20"},
                {"name": "Social security", "effect": "deduction", "held_for": "social_security", "percent": "4.5"},
                {"name": "Employer social security", "effect": "employer", "percent": "4.5"}]}]}),
            NOW,
        )
        .expect("opened");
        let id = field(&run, "id").to_string();
        revision::approve(&graph, &scope, &id, field(&run, "revision"), NOW).expect("approved");
        (graph, scope, id)
    }

    fn entries(graph: &MemoryGraph, scope: &BookScope) -> Vec<Value> {
        Records::new(graph, JOURNAL_ENTRY)
            .list(scope, 10)
            .expect("entries")
    }

    fn status(graph: &MemoryGraph, scope: &BookScope, id: &str) -> Value {
        registry::run(graph, scope, id).expect("the run")["status"].clone()
    }

    #[test]
    fn an_approved_run_is_one_entry_however_often_it_is_posted() {
        let (graph, scope, id) = approved();
        let posted = commit(&graph, &scope, &id, &json!({}), NOW).expect("posted");
        assert_eq!(posted["status"], json!("posted"));
        assert_eq!(
            commit(&graph, &scope, &id, &json!({}), NOW).expect("the same"),
            posted
        );
        let held = entries(&graph, &scope);
        assert_eq!(held.len(), 1);
        assert_eq!(held[0]["id"], posted["journal_entry_id"]);
        assert_eq!(held[0]["entry_date"], json!("2026-11-30"));
        let row = books::list_runs(&graph, &scope, &json!({})).expect("runs")[0].clone();
        assert_eq!(row["net_pay"], json!("755.000000"));
        assert_eq!(row["paye"], json!("200.000000"));
        assert_eq!(row["nassa"], json!("45.000000"));
        assert_eq!(row["total_cost"], json!("1045.000000"));
    }

    #[test]
    fn a_posting_that_stopped_before_the_run_was_told_is_finished() {
        let (graph, scope, id) = approved();
        let run = revision::begin_posting(&graph, &scope, &id, NOW).expect("taken");
        books::post_run(&graph, &scope, &posting(&run, &json!({}))).expect("in the books");
        // the process stops here, and somebody asks again later
        let posted = commit(&graph, &scope, &id, &json!({}), NOW + 600.0).expect("finished");
        assert_eq!(posted["status"], json!("posted"));
        assert_eq!(entries(&graph, &scope).len(), 1);
    }

    #[test]
    fn a_run_the_books_refuse_can_be_tried_again() {
        let (graph, scope, id) = approved();
        let refused = commit(&graph, &scope, &id, &json!({"wages_account": "9999"}), NOW);
        assert!(refused
            .expect_err("no such account")
            .to_string()
            .contains("9999"));
        assert_eq!(status(&graph, &scope, &id), json!("approved"));
        assert!(entries(&graph, &scope).is_empty());
        commit(&graph, &scope, &id, &json!({}), NOW).expect("posted");
    }

    #[test]
    fn a_payroll_of_the_same_name_with_other_figures_is_not_taken_for_this_one() {
        let (graph, scope, id) = approved();
        books::post_run(
            &graph,
            &scope,
            &json!({"period": "2026-11", "reference": "PAY 1", "gross": "900.00"}),
        )
        .expect("typed in by hand");
        let error = commit(&graph, &scope, &id, &json!({}), NOW).expect_err("refused");
        assert!(error.to_string().contains("other figures"), "{error}");
        assert_eq!(entries(&graph, &scope).len(), 1);
        // and the run is not stuck: it can be cancelled and opened under another name
        assert_eq!(status(&graph, &scope, &id), json!("approved"));
    }
}
