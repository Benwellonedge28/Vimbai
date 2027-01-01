//! What filtering a journal of a thousand entries to one account costs, and that exactly the three lines on it come back. Run with `cargo bench -p vimbai_ledger_services --bench journal_queries`.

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

use vimbai_ledger_services::queries::filters::Filter;
use vimbai_ledger_services::queries::{run, QueryRequest};

fn main() {
    let mut rows: Vec<Value> = (0..1001)
        .map(|n| entry(&format!("e{n}"), "2026-03-02", "payables", "1"))
        .collect();
    for n in 0..3 {
        rows.push(entry(&format!("match{n}"), "2026-03-03", "cash", "1"));
    }
    let journal = journal(&rows);
    let started = std::time::Instant::now();
    let found = run(
        &journal,
        &QueryRequest::new(vec![Filter::Accounts(vec!["cash".into()])]),
        1,
    );
    let elapsed = started.elapsed();
    assert_eq!(found.rows.len(), 3);
    println!("1,004 entries filtered in {elapsed:?}; exactly the three on account cash came back");
}
