use serde_json::{json, Value};
use vimbai_common::temporal::{read_date, CivilDate};
use vimbai_store::fake::MemoryGraph;
use vimbai_store::BookScope;

use super::{change_group, make_group, place_account, remove, totals};

const NOW: &str = "2026-12-28T10:00:00Z";

fn day(text: &str) -> CivilDate {
    read_date(text).expect("a day")
}

fn book() -> (MemoryGraph, BookScope) {
    let graph = MemoryGraph::new();
    let scope = BookScope::new("user-1", "book-1");
    crate::chart::seed_opening_chart(&graph, &scope, "business").expect("a chart");
    (graph, scope)
}

fn group(graph: &MemoryGraph, scope: &BookScope, code: &str, name: &str, parent: &str) -> Value {
    make_group(
        graph,
        scope,
        &json!({"code": code, "name": name, "parent_code": parent, "from": "2026-01-01"}),
        day("2026-12-28"),
        NOW,
    )
    .expect("a group")
}

fn place(
    graph: &MemoryGraph,
    scope: &BookScope,
    account: &str,
    code: &str,
    from: &str,
) -> Result<Value, vimbai_store::StoreError> {
    place_account(
        graph,
        scope,
        &json!({"account_number": account, "group_code": code, "from": from}),
        day("2026-12-28"),
        NOW,
    )
}

fn sale(graph: &MemoryGraph, scope: &BookScope, amount: &str) {
    crate::ledger_book::create_entry(
        graph,
        scope,
        &json!({"entry_date": "2026-03-01", "description": "a sale", "reference_number": format!("S-{amount}"),
                "source_module": "Manual", "status": "posted", "created_at": "2026-03-01T09:00:00",
                "lines": [{"account_number": "1000", "debit": amount, "credit": "0.00"},
                          {"account_number": "4000", "debit": "0.00", "credit": amount}]}),
    )
    .expect("a sale");
}

fn on(graph: &MemoryGraph, scope: &BookScope, date: &str) -> Value {
    totals(graph, scope, &json!({"date": date}), day("2026-12-28")).expect("the totals")
}

fn find<'a>(answer: &'a Value, code: &str) -> &'a Value {
    answer["groups"]
        .as_array()
        .expect("groups")
        .iter()
        .find(|one| one["code"] == code)
        .unwrap_or_else(|| panic!("no group {code}"))
}

#[test]
fn a_group_counts_its_own_accounts_and_those_of_the_groups_under_it_once_each() {
    let (graph, scope) = book();
    sale(&graph, &scope, "150.00");
    group(&graph, &scope, "A", "Assets", "");
    group(&graph, &scope, "A1", "Current assets", "A");
    place(&graph, &scope, "1000", "A1", "2026-01-01").expect("placed");
    let answer = on(&graph, &scope, "2026-06-30");
    assert_eq!(find(&answer, "A1")["accounts"], json!(["1000"]));
    assert_eq!(find(&answer, "A1")["debit"], json!("150.000000"));
    assert_eq!(find(&answer, "A")["accounts"], json!([]));
    assert_eq!(find(&answer, "A")["net"], json!("150.000000"));
    assert_eq!(find(&answer, "A1")["parent_code"], json!("A"));
    let ungrouped: Vec<&str> = answer["ungrouped"]
        .as_array()
        .expect("ungrouped")
        .iter()
        .filter_map(|one| one["account_number"].as_str())
        .collect();
    assert!(
        ungrouped.contains(&"4000") && !ungrouped.contains(&"1000"),
        "{ungrouped:?}"
    );
}

#[test]
fn a_group_cannot_sit_under_itself_or_under_a_group_below_it() {
    let (graph, scope) = book();
    group(&graph, &scope, "A", "Assets", "");
    group(&graph, &scope, "A1", "Current assets", "A");
    let looped = change_group(
        &graph,
        &scope,
        &json!({"code": "A", "parent_code": "A1", "from": "2026-02-01"}),
        day("2026-12-28"),
        NOW,
    );
    assert!(looped.is_err(), "{looped:?}");
    let answer = on(&graph, &scope, "2026-03-01");
    assert_eq!(find(&answer, "A")["parent_code"], Value::Null);
}

#[test]
fn two_groups_cannot_share_a_code_on_the_same_day() {
    let (graph, scope) = book();
    group(&graph, &scope, "A", "Assets", "");
    let twice = make_group(
        &graph,
        &scope,
        &json!({"code": "A", "name": "Again", "from": "2026-01-01"}),
        day("2026-12-28"),
        NOW,
    );
    assert!(twice.is_err(), "{twice:?}");
}

#[test]
fn a_rename_from_a_day_leaves_earlier_days_as_they_were() {
    let (graph, scope) = book();
    group(&graph, &scope, "A", "Assets", "");
    change_group(
        &graph,
        &scope,
        &json!({"code": "A", "name": "What we own", "from": "2026-07-01"}),
        day("2026-12-28"),
        NOW,
    )
    .expect("renamed");
    assert_eq!(
        find(&on(&graph, &scope, "2026-06-30"), "A")["name"],
        json!("Assets")
    );
    assert_eq!(
        find(&on(&graph, &scope, "2026-07-01"), "A")["name"],
        json!("What we own")
    );
}

#[test]
fn an_account_moves_between_groups_on_a_day_and_is_in_one_at_a_time() {
    let (graph, scope) = book();
    group(&graph, &scope, "A", "Assets", "");
    group(&graph, &scope, "B", "Other", "");
    place(&graph, &scope, "1000", "A", "2026-01-01").expect("placed");
    place(&graph, &scope, "1000", "B", "2026-07-01").expect("moved");
    assert_eq!(
        find(&on(&graph, &scope, "2026-06-30"), "A")["accounts"],
        json!(["1000"])
    );
    let later = on(&graph, &scope, "2026-07-01");
    assert_eq!(find(&later, "A")["accounts"], json!([]));
    assert_eq!(find(&later, "B")["accounts"], json!(["1000"]));
    place(&graph, &scope, "1000", "", "2026-09-01").expect("taken out");
    assert_eq!(
        find(&on(&graph, &scope, "2026-09-01"), "B")["accounts"],
        json!([])
    );
}

#[test]
fn an_account_the_book_does_not_hold_or_a_group_it_does_not_have_is_refused() {
    let (graph, scope) = book();
    group(&graph, &scope, "A", "Assets", "");
    assert!(place(&graph, &scope, "9999", "A", "2026-01-01").is_err());
    assert!(place(&graph, &scope, "1000", "Z", "2026-01-01").is_err());
    assert!(place(&graph, &scope, "1000", "A", "1 March").is_err());
}

#[test]
fn a_group_that_still_holds_something_is_not_removed() {
    let (graph, scope) = book();
    let assets = group(&graph, &scope, "A", "Assets", "");
    let current = group(&graph, &scope, "A1", "Current assets", "A");
    let key = assets["key"].as_str().expect("a key");
    assert!(remove(&graph, &scope, key, NOW).is_err());
    remove(&graph, &scope, current["key"].as_str().expect("a key"), NOW).expect("removed");
    remove(&graph, &scope, key, NOW).expect("removed");
    assert_eq!(on(&graph, &scope, "2026-03-01")["groups"], json!([]));
}

#[test]
fn a_book_without_groups_says_so_and_lists_every_account_apart() {
    let (graph, scope) = book();
    let answer = on(&graph, &scope, "2026-03-01");
    assert_eq!(answer["groups"], json!([]));
    assert!(answer["note"]
        .as_str()
        .expect("a note")
        .contains("no groups yet"));
    assert!(!answer["ungrouped"]
        .as_array()
        .expect("ungrouped")
        .is_empty());
}
