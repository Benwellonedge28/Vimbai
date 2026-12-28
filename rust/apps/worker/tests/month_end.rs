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
fn a_personal_book_has_the_accounts_opened_for_it() {
    let (graph, scope) = book_with_a_van("personal");
    tick_book(&graph, &scope, first_of_december()).expect("a tick");
    assert_eq!(entries(&graph, &scope).len(), 1);
    assert_eq!(closed(&graph, &scope), ["2026-11"]);
}

/// The worker was off from the middle of November to the tenth of February.
fn tenth_of_february() -> f64 {
    common::dates::instant_of("2027-02-10").expect("a date")
}

#[test]
fn months_the_worker_missed_are_made_up_in_order() {
    let (graph, scope) = book_with_a_van("business");
    // bought while the worker was off: November and December are not its months
    assets::fixed_assets_register::create_asset(
        &graph,
        &scope,
        &json!({
            "asset_code": "D1", "asset_name": "Desk", "category": "furniture",
            "acquisition_cost": "600.00", "acquisition_date": "2027-01-05", "useful_life_years": 5,
        }),
    )
    .expect("a desk");
    let ran = tick_book(&graph, &scope, tenth_of_february()).expect("a tick");
    assert_eq!(ran.len(), 6, "{ran:?}");
    assert!(
        ran.iter().all(|run| run["status"] == json!("completed")),
        "{ran:?}"
    );
    let mut dates: Vec<String> = entries(&graph, &scope)
        .iter()
        .map(|entry| field(entry, "entry_date").to_string())
        .collect();
    dates.sort();
    assert_eq!(
        dates,
        ["2026-11-30", "2026-12-31", "2027-01-31", "2027-01-31"]
    );
    assert_eq!(closed(&graph, &scope), ["2026-11", "2026-12", "2027-01"]);
    assert!(tick_book(&graph, &scope, tenth_of_february())
        .expect("a tick")
        .is_empty());
}

#[test]
fn months_a_rule_was_switched_off_are_not_made_up() {
    let (graph, scope) = book_with_a_van("business");
    let rules = automation::automations::automations(&graph, &scope, &json!({})).expect("rules");
    for rule in rules.as_array().expect("rules") {
        for now in [NOVEMBER, tenth_of_february()] {
            automation::automations::toggle_automation(&graph, &scope, field(rule, "id"), now)
                .expect("a toggle");
        }
    }
    tick_book(&graph, &scope, tenth_of_february()).expect("a tick");
    assert_eq!(closed(&graph, &scope), ["2027-01"]);
    assert_eq!(entries(&graph, &scope).len(), 1);
}

#[test]
fn a_month_whose_depreciation_cannot_be_posted_is_left_open_and_the_owner_is_told() {
    let (graph, scope) = book_with_a_van("business");
    let assets = Records::new(&graph, store::FIXED_ASSET);
    let van = assets.list(&scope, 1).expect("the van").remove(0);
    // charged by the day with no life to spread the cost over, so the month's cost cannot be worked out
    assets
        .update(
            &scope,
            field(&van, "id"),
            &json!({"depreciation_method": "time_based", "useful_life_years": 0}),
        )
        .expect("an unfinished van");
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

#[test]
fn rent_is_posted_every_month_before_the_month_is_closed() {
    let graph = SqliteGraph::in_memory().expect("a store");
    let scope = BookScope::new("user-1", "book-1");
    accounting::chart::seed_opening_chart(&graph, &scope, "business").expect("a chart");
    automation_hands::standard::install_standard_rules(&graph, &scope, NOVEMBER).expect("rules");
    let accounts = accounting::ledger_book::list_accounts(&graph, &scope).expect("accounts");
    let of = |kind: &str| {
        let mut rows = accounts.as_array().expect("rows").iter();
        let row = rows.find(|row| field(row, "account_type").eq_ignore_ascii_case(kind));
        field(row.expect("an account"), "account_number").to_owned()
    };
    let rent = json!({
        "description": "Rent", "unit": "month", "first_date": "2026-11-30",
        "lines": [
            {"account_number": of("expense"), "debit": "750.00", "credit": "0"},
            {"account_number": of("asset"), "debit": "0", "credit": "750.00"},
        ],
    });
    accounting::repeating_entries::create(&graph, &scope, &rent, "2026-11-18").expect("kept");
    for _ in 0..2 {
        automation_hands::standard::install_repeating_rule(&graph, &scope, NOVEMBER)
            .expect("a rule");
    }
    let day = 86_400.0;
    let mut now = NOVEMBER;
    while now < first_of_december() + 31.0 * day {
        now += day;
        tick_book(&graph, &scope, now).expect("a tick");
    }
    let mut dates: Vec<String> = entries(&graph, &scope)
        .iter()
        .map(|entry| field(entry, "entry_date").to_owned())
        .collect();
    dates.sort();
    assert_eq!(dates, ["2026-11-30", "2026-12-30"]);
    assert_eq!(closed(&graph, &scope), ["2026-11", "2026-12"]);
    // the days without rent told nobody anything
    let inbox = notifications::notifications::inbox_of(&graph, &scope, "user-1", &json!({}))
        .expect("the inbox");
    let about_rent = inbox["notifications"]
        .as_array()
        .expect("messages")
        .iter()
        .filter(|one| field(one, "message").starts_with("Post repeating entries"))
        .count();
    assert_eq!(about_rent, 2);
}

#[test]
fn a_month_ends_when_it_ends_where_the_business_is() {
    let hour = 3_600.0;
    let midnight = first_of_december();
    // New York is five hours behind and Harare two hours ahead
    for (zone, too_early, over) in [
        ("America/New_York", 4.9, 5.0),
        ("Africa/Harare", -2.1, -2.0),
    ] {
        let (graph, scope) = book_with_a_van("business");
        let now = common::temporal::Instant::from_unix_seconds(NOVEMBER as i64).expect("a moment");
        // the rules were there before the zone was said
        vimbai_books::configuration::time_zone::change(
            &graph,
            &scope,
            &json!({"time_zone": zone}),
            now,
        )
        .expect("a zone");
        let early = tick_book(&graph, &scope, midnight + too_early * hour).expect("a tick");
        assert!(early.is_empty(), "{zone}: {early:?}");
        tick_book(&graph, &scope, midnight + over * hour).expect("a tick");
        assert_eq!(closed(&graph, &scope), ["2026-11"], "{zone}");
        assert_eq!(
            field(&entries(&graph, &scope)[0], "entry_date"),
            "2026-11-30"
        );
        // and the next month as well, once
        let january = common::dates::first_of_next_month(midnight);
        tick_book(&graph, &scope, january + too_early * hour).expect("a tick");
        assert_eq!(closed(&graph, &scope).len(), 1, "{zone}");
        tick_book(&graph, &scope, january + over * hour).expect("a tick");
        assert_eq!(closed(&graph, &scope), ["2026-11", "2026-12"], "{zone}");
    }
}

#[test]
fn rent_is_posted_when_its_day_begins_where_the_business_is() {
    let (graph, scope) = book_with_a_van("business");
    let now = common::temporal::Instant::from_unix_seconds(NOVEMBER as i64).expect("a moment");
    let zone = json!({"time_zone": "Africa/Harare"});
    vimbai_books::configuration::time_zone::change(&graph, &scope, &zone, now).expect("a zone");
    let accounts = accounting::ledger_book::list_accounts(&graph, &scope).expect("accounts");
    let of = |kind: &str| {
        let mut rows = accounts.as_array().expect("accounts").iter();
        rows.find(|row| field(row, "account_type").eq_ignore_ascii_case(kind))
            .expect("an account")["account_number"]
            .clone()
    };
    let rent = json!({
        "description": "Rent", "unit": "month", "first_date": "2026-12-05",
        "lines": [
            {"account_number": of("expense"), "debit": "750.00", "credit": "0"},
            {"account_number": of("asset"), "debit": "0", "credit": "750.00"},
        ],
    });
    accounting::repeating_entries::create(&graph, &scope, &rent, "2026-11-18").expect("kept");
    automation_hands::standard::install_repeating_rule(&graph, &scope, NOVEMBER).expect("a rule");
    let rents = |graph: &SqliteGraph| {
        let mut rows = entries(graph, &scope);
        rows.retain(|row| field(row, "entry_date") == "2026-12-05");
        rows.len()
    };
    let fifth = first_of_december() + 4.0 * 86_400.0;
    tick_book(&graph, &scope, fifth - 2.1 * 3_600.0).expect("a tick");
    assert_eq!(rents(&graph), 0);
    tick_book(&graph, &scope, fifth - 2.0 * 3_600.0).expect("a tick");
    assert_eq!(rents(&graph), 1);
}
