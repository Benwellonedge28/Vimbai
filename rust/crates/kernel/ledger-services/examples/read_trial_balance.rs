//! Reading a trial balance: 6 and 4 of debits against 10 of credit, at one cut. Run with `cargo run -p vimbai_ledger_services --example read_trial_balance`.

#![forbid(unsafe_code)]

use serde_json::{json, Value};
use vimbai_ledger_services::journal_read::journal_reader::{from_rows, Journal};

fn journal(rows: &[Value]) -> Journal {
    from_rows("b", rows).expect("a journal")
}

use std::collections::BTreeSet;
use vimbai_ledger_services::ledger_read::ledger_window::Window;
use vimbai_ledger_services::trial_balance::builder::build;
use vimbai_ledger_services::trial_balance::request::{Kind, TrialBalanceRequest};

fn main() {
    let rows = [
        json!({"id": "e1", "status": "posted", "entry_date": "2026-03-01", "lines": [
            {"account_number": "cash", "debit": "6", "credit": "0"}, {"account_number": "receivables", "debit": "4", "credit": "0"},
            {"account_number": "sales", "debit": "0", "credit": "10"}]}),
    ];
    let chart: BTreeSet<String> = [
        "cash".to_owned(),
        "receivables".to_owned(),
        "sales".to_owned(),
    ]
    .into();
    let built = build(
        &journal(&rows),
        &TrialBalanceRequest {
            kind: Kind::Closing,
            window: Window::default(),
            accounts: None,
        },
        &chart,
    );
    for row in &built.rows {
        println!("{:?}", row);
    }
    println!("balances at this cut: {}", built.balances());
}
