#![forbid(unsafe_code)]
//! The two rules every Book starts with, run by the clock on a real store: the month's depreciation must be in the
//! ledger before the month is locked.

use serde_json::{json, Value};
use store::read::field;
use store::{sqlite::SqliteGraph, BookScope, Records, JOURNAL_ENTRY};
use vimbai_worker::tick_book;

/// 2026-11-18T09:00:00Z
const NOVEMBER: f64 = 1_794_992_400.0;

fn first_of_december() -> f64 {
    common::dates::first_of_next_month(NOVEMBER)
}

fn book_with_a_van(tier: &str) -> (SqliteGraph, BookScope) {
    let graph = SqliteGraph::in_memory().expect("a store");
    let scope = BookScope::new("user-1", "book-1");
    accounting::chart::seed_opening_chart(&graph, &scope, tier).expect("a chart");
    automation_hands::standard::install_standard_rules(&graph, &scope, NOVEMBER).expect("rules");
    assets::fixed_assets_register::create_asset(
        &graph,
        &scope,
        &json!({
            "asset_code": "V1", "asset_name": "Delivery van", "category": "vehicles",
            "acquisition_cost": "1200.00", "acquisition_date": "2026-01-01", "useful_life_years": 10,
        }),
    )
    .expect("a van");
    (graph, scope)
}

fn entries(graph: &SqliteGraph, scope: &BookScope) -> Vec<Value> {
    Records::new(graph, JOURNAL_ENTRY)
        .list(scope, 10)
        .expect("entries")
}

fn closed(graph: &SqliteGraph, scope: &BookScope) -> Vec<String> {
    accounting::periods::closed_months(graph, scope).expect("months")
}

#[test]
fn the_month_closes_with_its_depreciation_in_the_ledger() {
    // rule ids are random, and once decided which rule ran first; twenty Books cover both orders
    for _ in 0..20 {
        let (graph, scope) = book_with_a_van("business");
        let ran = tick_book(&graph, &scope, first_of_december()).expect("a tick");
        assert_eq!(ran.len(), 2);
        assert!(
            ran.iter().all(|run| run["status"] == json!("completed")),
            "{ran:?}"
        );
        let posted = entries(&graph, &scope);
        assert_eq!(posted.len(), 1);
        assert_eq!(field(&posted[0], "entry_date"), "2026-11-30");
        assert_eq!(closed(&graph, &scope), ["2026-11"]);

        // and December follows, with its own entry
        let january = common::dates::first_of_next_month(first_of_december());
        tick_book(&graph, &scope, january).expect("a tick");
        assert_eq!(entries(&graph, &scope).len(), 2);
        assert_eq!(closed(&graph, &scope), ["2026-11", "2026-12"]);
    }
}

#[test]
fn a_month_whose_depreciation_cannot_be_posted_is_left_open_and_the_owner_is_told() {
    // a personal chart has no account for depreciation
    let (graph, scope) = book_with_a_van("personal");
    let ran = tick_book(&graph, &scope, first_of_december()).expect("a tick");
    assert!(
        ran.iter().all(|run| run["status"] == json!("failed")),
        "{ran:?}"
    );
    assert!(entries(&graph, &scope).is_empty());
    assert!(closed(&graph, &scope).is_empty());
    let inbox = notifications::notifications::inbox_of(&graph, &scope, "user-1", &json!({}))
        .expect("the inbox")
        .to_string();
    assert!(inbox.contains("Delivery van"), "{inbox}");
}
