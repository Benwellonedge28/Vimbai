//! What streaming a journal's lines costs, and that a stream cut short says so. Run with `cargo bench -p vimbai_ledger_services --bench ledger_streaming`.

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

use vimbai_ledger_services::queries::streaming::completion::Ended;
use vimbai_ledger_services::queries::streaming::reader::stream;
use vimbai_ledger_services::queries::{run, QueryRequest};

fn main() {
    let rows: Vec<Value> = (0..1001)
        .map(|n| entry(&format!("e{n}"), "2026-03-02", "cash", "1"))
        .collect();
    let found = run(&journal(&rows), &QueryRequest::new(vec![]), 1);
    let mut sent = 0;
    let started = std::time::Instant::now();
    let ended = stream(&found.rows, 1000, || false, |_| sent += 1);
    let elapsed = started.elapsed();
    assert_eq!(ended, Ended::BudgetSpent);
    assert_eq!(sent, 1000);
    println!("1,000 of 2,002 lines streamed in {elapsed:?}; the stream said it stopped short");
}
