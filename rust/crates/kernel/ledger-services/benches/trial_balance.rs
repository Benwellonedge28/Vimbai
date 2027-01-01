//! What building a trial balance over a thousand entries costs, and that equal figures in two currencies do not balance. Run with `cargo bench -p vimbai_ledger_services --bench trial_balance`.

#![forbid(unsafe_code)]

use serde_json::{json, Value};
use vimbai_ledger_services::journal_read::journal_reader::{from_rows, Journal};

fn entry(id: &str, day: &str, account: &str, amount: &str) -> Value {
    json!({"id": id, "status": "posted", "entry_date": day, "created_at": format!("{day}T09:00:00Z"), "lines": [
        {"account_number": account, "debit": amount, "credit": "0", "line_no": 1},
        {"account_number": "sales", "debit": "0", "credit": amount, "line_no": 2}]})
}

fn journal(rows: &[Value]) -> Journal {
    from_rows("b", rows).expect("a journal")
}

use std::collections::BTreeSet;
use vimbai_ledger_services::ledger_read::ledger_window::Window;
use vimbai_ledger_services::trial_balance::builder::build;
use vimbai_ledger_services::trial_balance::request::{Kind, TrialBalanceRequest};

fn main() {
    let mut rows: Vec<Value> = (0..1000)
        .map(|n| entry(&format!("e{n}"), "2026-03-02", "cash", "1"))
        .collect();
    rows.push(json!({"id": "fx", "status": "posted", "entry_date": "2026-03-02", "lines": [
        {"account_number": "cash", "debit": "20", "credit": "0", "currency": "USD", "line_no": 1},
        {"account_number": "sales", "debit": "0", "credit": "20", "currency": "EUR", "line_no": 2}]}));
    let chart: BTreeSet<String> = ["cash".to_owned(), "sales".to_owned()].into();
    let request = TrialBalanceRequest {
        kind: Kind::Closing,
        window: Window::default(),
        accounts: None,
    };
    let started = std::time::Instant::now();
    let built = build(&journal(&rows), &request, &chart);
    let elapsed = started.elapsed();
    assert!(
        !built.balances(),
        "20 dollars against 20 euros is not a balance"
    );
    println!("a trial balance of 1,001 entries built in {elapsed:?}; 20 dollars were not taken to balance 20 euros");
}
