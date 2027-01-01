//! A restore holding two of three entries is not ready to switch to. Run with `cargo run -p vimbai_ledger_services --example verify_restored_history`.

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
use vimbai_ledger_services::recovery_verification::compare;

fn main() {
    let source = journal(&[
        entry("e1", "2026-03-01", "cash", "1"),
        entry("e2", "2026-03-02", "cash", "2"),
        entry("e3", "2026-03-03", "cash", "3"),
    ]);
    let restored = journal(&[
        entry("e1", "2026-03-01", "cash", "1"),
        entry("e2", "2026-03-02", "cash", "2"),
    ]);
    let chart: BTreeSet<String> = ["cash".to_owned(), "sales".to_owned()].into();
    let report = compare(&source, &restored, &chart, &chart);
    println!(
        "missing {:?}; ready to switch to: {}",
        report.missing,
        report.matches()
    );
}
