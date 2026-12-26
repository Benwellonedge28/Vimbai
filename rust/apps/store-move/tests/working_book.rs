#![forbid(unsafe_code)]
//! A business Book that has been used is moved, compared, and used again where it arrived.

use serde_json::{json, Value};
use vimbai_service_accounting::{chart, ledger_book, payroll as wages};
use vimbai_service_payroll::benefits;
use vimbai_store::{BookScope, Graph};
use vimbai_store_move::{cutover, move_guarded, Receipt, Store};
use vimbai_test_support::TestSchema;

fn scope() -> BookScope {
    BookScope::new("user-1", "book-1")
}

fn month(period: &str) -> Value {
    json!({"period": period, "reference": format!("PAY {period}"), "gross": "1000.00", "paye": "200.00"})
}

/// Two days of leave a month for three months, all written at one moment, one day taken in the last.
fn leave(graph: &dyn Graph, period: &str, taken: &str) -> Value {
    benefits::accrue_leave(
        graph,
        &scope(),
        &json!({"employee_id": "rudo", "leave_type": "annual", "period": period, "accrued_days": "2",
                "taken_days": taken, "created_at": "2026-12-01T00:00:00Z"}),
    )
    .expect("leave")
}

fn use_the_book(name: &str) {
    let store = Store::open(name).expect("a store");
    let graph = store.graph();
    chart::seed_opening_chart(graph, &scope(), "business").expect("a chart");
    for period in ["2026-10", "2026-11"] {
        wages::post_run(graph, &scope(), &month(period)).expect("posted");
    }
    leave(graph, "2026-09", "0");
    leave(graph, "2026-10", "0");
    leave(graph, "2026-11", "1");
}

fn moved(from: &str, to: &str) -> Receipt {
    assert!(cutover(from, to, 1000).expect("a plan").destination_empty);
    let receipt = move_guarded(from, to, 1000, None, false, false).expect("moved");
    assert!(receipt.faithful(), "{}", receipt.to_text());
    receipt
}

fn works_after_the_move(name: &str) {
    let store = Store::open(name).expect("a store");
    let graph = store.graph();
    // the leave carries on from the last balance, not from the first
    assert_eq!(leave(graph, "2026-12", "0")["balance_days"], json!(7.0));
    wages::post_run(graph, &scope(), &month("2026-12")).expect("posted");
    assert!(
        wages::post_run(graph, &scope(), &month("2026-11")).is_err(),
        "a month posted before the move is not posted again"
    );
    let chain = ledger_book::verify_chain(graph, &scope()).expect("a chain");
    assert_eq!(chain["valid"], json!(true), "{chain}");
}

#[test]
fn a_used_book_moves_whole_and_carries_on() {
    let folder = std::env::temp_dir().join(format!("vimbai-used-book-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder");
    let name = |file: &str| format!("sqlite:{}", folder.join(file).display());
    let (from, to) = (name("from.db"), name("to.db"));
    use_the_book(&from);
    moved(&from, &to);
    works_after_the_move(&to);

    // a store holding only what another crate keeps is not an empty one
    let other = name("other.db");
    leave(
        Store::open(&other).expect("a store").graph(),
        "2026-09",
        "0",
    );
    let refused = move_guarded(&from, &other, 1000, None, false, false).expect_err("occupied");
    assert!(refused.to_string().contains("already holds"), "{refused}");
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_used_book_moves_into_postgres_and_carries_on() {
    let Some(database) = TestSchema::open("vimbai_used_book") else {
        eprintln!("no VIMBAI_TEST_POSTGRES, so this skips");
        return;
    };
    let folder = std::env::temp_dir().join(format!("vimbai-to-postgres-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder");
    let from = format!("sqlite:{}", folder.join("from.db").display());
    let to = format!("postgres:{}", database.dsn());
    use_the_book(&from);
    moved(&from, &to);
    works_after_the_move(&to);
    let _ = std::fs::remove_dir_all(&folder);
}
