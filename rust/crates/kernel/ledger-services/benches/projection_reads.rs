//! What checking kept balances against a thousand and one entries costs, and that a drifted one is caught. Run with `cargo bench -p vimbai_ledger_services --bench projection_reads`.

#![forbid(unsafe_code)]

use serde_json::{json, Value};
use vimbai_ledger_services::journal_read::journal_reader::{from_rows, Journal};

fn entry(id: &str, day: &str, account: &str, amount: &str) -> Value {
    json!({"id": id, "status": "posted", "entry_date": day, "created_at": format!("{day}T09:00:00Z"), "lines": [
        {"account_number": account, "debit": amount, "credit": "0", "line_no": 1},
        {"account_number": "4000", "debit": "0", "credit": amount, "line_no": 2}]})
}

fn journal(rows: &[Value]) -> Journal {
    from_rows("b", rows).expect("a journal")
}

use vimbai_common::Money;
use vimbai_ledger_services::projections::balance_projection::balances;
use vimbai_ledger_services::projections::verification::agrees;

fn main() {
    let rows: Vec<Value> = (0..1001)
        .map(|n| entry(&format!("e{n}"), "2026-03-02", "1000", "1"))
        .collect();
    let journal = journal(&rows);
    let mut kept = balances(&journal);
    kept.insert(
        ("1000".into(), String::new()),
        Money::parse("1002").expect("an amount"),
    );
    let started = std::time::Instant::now();
    let differing = agrees(&kept, &journal);
    let elapsed = started.elapsed();
    assert_eq!(differing.len(), 1);
    println!("a kept balance checked against 1,001 entries in {elapsed:?}; the drifted figure was not accepted");
}
