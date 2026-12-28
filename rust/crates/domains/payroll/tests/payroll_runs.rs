#![forbid(unsafe_code)]
//! A pay run from draft to posted, on the stores that keep it.

use serde_json::{json, Value};
use vimbai_service_payroll::payroll_runs::{registry, revision};
use vimbai_store::{
    dump::Dump, fake::MemoryGraph, sqlite::SqliteGraph, BookScope, Graph, Records, StoreError,
    PAY_RUN_REVISION,
};

const NOW: f64 = 1_798_000_000.0;

fn scope() -> BookScope {
    BookScope::new("user-1", "book-1")
}

fn november(reference: &str, people: &[(&str, &str)]) -> Value {
    json!({
        "period": "2026-11",
        "reference": reference,
        "for_everyone": [
            {"name": "Tax", "effect": "deduction", "held_for": "income_tax", "percent": "20"},
            {"name": "Employer pension", "effect": "employer", "percent": "5"}],
        "people": people.iter().map(|(name, pay)| json!({
            "name": name,
            "items": [{"name": "Salary", "effect": "earning", "amount": pay}]})).collect::<Vec<_>>(),
    })
}

fn open(graph: &impl Graph, payload: &Value) -> Result<Value, StoreError> {
    registry::open(graph, &scope(), "USD", payload, NOW)
}

fn word<'a>(run: &'a Value, key: &str) -> &'a str {
    run[key].as_str().unwrap_or("")
}

#[test]
fn a_run_goes_from_draft_to_posted_and_keeps_what_it_was() {
    let graph = SqliteGraph::in_memory().expect("a store");
    let run = open(
        &graph,
        &november("PAY 1", &[("Rudo", "1000.00"), ("Tino", "500.00")]),
    )
    .expect("opened");
    assert_eq!(run["status"], json!("draft"));
    assert_eq!(run["totals"]["net"], json!("1200.000000"));
    assert_eq!(run["totals"]["cost"], json!("1575.000000"));
    assert_eq!(run["people"][0]["net"], json!("800.000000"));
    let id = word(&run, "id").to_string();

    // not before somebody approved it
    assert!(revision::begin_posting(&graph, &scope(), &id, NOW).is_err());
    let run = revision::approve(&graph, &scope(), &id, word(&run, "revision"), NOW).expect("yes");
    assert_eq!(run["approved_by"], json!("user-1"));
    let run = revision::begin_posting(&graph, &scope(), &id, NOW).expect("taken");
    let run = revision::posted(&graph, &scope(), &run, "journal-1", NOW).expect("posted");
    assert_eq!(run["journal_entry_id"], json!("journal-1"));

    // once it is in the books nothing changes it, and posting again answers what is there
    let mut again = november("PAY 1", &[("Rudo", "2000.00")]);
    again["revision"] = run["revision"].clone();
    assert!(revision::change(&graph, &scope(), &id, &again, NOW).is_err());
    assert!(revision::cancel(&graph, &scope(), &id, word(&run, "revision"), NOW).is_err());
    assert_eq!(
        revision::begin_posting(&graph, &scope(), &id, NOW).expect("the same"),
        run
    );

    let history = Records::new(&graph, PAY_RUN_REVISION)
        .list(&scope(), 10)
        .expect("history");
    assert_eq!(history.len(), 3);
    assert!(history
        .iter()
        .any(|row| row["what"] == json!("approved") && row["before"]["status"] == json!("draft")));
}

#[test]
fn changing_an_approved_run_takes_the_approval_away() {
    let graph = MemoryGraph::new();
    let run = open(&graph, &november("PAY 1", &[("Rudo", "1000.00")])).expect("opened");
    let id = word(&run, "id").to_string();
    let seen = word(&run, "revision").to_string();
    let mut change = november("PAY 1", &[("Rudo", "1100.00")]);
    change["revision"] = json!(seen);
    let changed = revision::change(&graph, &scope(), &id, &change, NOW).expect("changed");
    // the person approving was looking at 1000
    assert!(matches!(
        revision::approve(&graph, &scope(), &id, &seen, NOW),
        Err(StoreError::Conflict(_))
    ));
    let approved = revision::approve(&graph, &scope(), &id, word(&changed, "revision"), NOW)
        .expect("approved");
    change["revision"] = approved["revision"].clone();
    let changed = revision::change(&graph, &scope(), &id, &change, NOW).expect("changed");
    assert_eq!(changed["status"], json!("draft"));
    assert_eq!(changed["approved_by"], json!(""));
}

#[test]
fn nobody_is_paid_twice_for_a_month_unless_the_run_says_it_is_extra() {
    let graph = MemoryGraph::new();
    let first = open(&graph, &november("PAY 1", &[("Rudo", "1000.00")])).expect("opened");
    let mut second = november("PAY 2", &[("Tino", "500.00"), ("Rudo", "1000.00")]);
    let error = open(&graph, &second).expect_err("refused").to_string();
    assert!(error.contains("Rudo") && error.contains("PAY 1"), "{error}");
    second["run_type"] = json!("supplementary");
    open(&graph, &second).expect("said to be extra");

    // a cancelled run pays nobody, so its people are free again
    let id = word(&first, "id");
    revision::cancel(&graph, &scope(), id, word(&first, "revision"), NOW).expect("cancelled");
    open(&graph, &november("PAY 3", &[("Rudo", "1000.00")])).expect("opened");
}

#[test]
fn the_same_request_twice_opens_one_run() {
    let graph = SqliteGraph::in_memory().expect("a store");
    let asked = november("PAY 1", &[("Rudo", "1000.00")]);
    let first = open(&graph, &asked).expect("opened");
    assert_eq!(open(&graph, &asked).expect("the same"), first);
    let other = november("PAY 1", &[("Rudo", "1200.00")]);
    assert!(matches!(open(&graph, &other), Err(StoreError::Conflict(_))));
}

#[test]
fn a_posting_under_way_is_left_alone_until_it_has_clearly_stopped() {
    let graph = MemoryGraph::new();
    let run = open(&graph, &november("PAY 1", &[("Rudo", "1000.00")])).expect("opened");
    let id = word(&run, "id");
    revision::approve(&graph, &scope(), id, word(&run, "revision"), NOW).expect("approved");
    revision::begin_posting(&graph, &scope(), id, NOW).expect("taken");
    assert!(matches!(
        revision::begin_posting(&graph, &scope(), id, NOW + 5.0),
        Err(StoreError::Conflict(_))
    ));
    let taken = revision::begin_posting(&graph, &scope(), id, NOW + 600.0).expect("taken over");
    let back = revision::posting_refused(&graph, &scope(), &taken, NOW + 600.0).expect("back");
    assert_eq!(back["status"], json!("approved"));
}

#[test]
fn a_list_says_what_a_month_cost_and_not_who_earns_what() {
    let graph = MemoryGraph::new();
    open(&graph, &november("PAY 1", &[("Rudo", "1000.00")])).expect("opened");
    let listed =
        registry::runs(&graph, &scope(), &json!({"period": "2026-11"})).expect("the month");
    assert_eq!(listed[0]["totals"]["gross"], json!("1000.000000"));
    assert!(!listed.to_string().contains("Rudo"));
    let december = registry::runs(&graph, &scope(), &json!({"period": "2026-12"})).expect("none");
    assert_eq!(december, json!([]));
    // another Book sees nothing
    let other = BookScope::new("user-1", "book-2");
    assert_eq!(
        registry::runs(&graph, &other, &json!({"period": "2026-11"})).expect("none"),
        json!([])
    );
}

#[test]
fn a_run_goes_with_the_book_when_the_store_moves() {
    let (from, to) = (
        SqliteGraph::in_memory().expect("a store"),
        SqliteGraph::in_memory().expect("a store"),
    );
    let run = open(&from, &november("PAY 1", &[("Rudo", "1000.00")])).expect("opened");
    Dump::take(&from, 100)
        .expect("a dump")
        .restore(&to)
        .expect("restored");
    assert_eq!(
        registry::run(&to, &scope(), word(&run, "id")).expect("the run"),
        run
    );
}

#[test]
fn a_run_with_no_month_or_nobody_on_it_is_refused() {
    let graph = MemoryGraph::new();
    for (key, value) in [
        ("period", json!("2026-13")),
        ("period", json!("November")),
        ("reference", json!(" ")),
        ("run_type", json!("secret")),
        ("people", json!([])),
    ] {
        let mut asked = november("PAY 1", &[("Rudo", "1000.00")]);
        asked[key] = value.clone();
        assert!(open(&graph, &asked).is_err(), "{key} {value}");
    }
    let twice = november("PAY 1", &[("Rudo", "1.00"), ("Rudo", "2.00")]);
    assert!(open(&graph, &twice).is_err());
}
