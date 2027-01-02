//! What paging eleven entries costs, four at a time, each read once. Run with `cargo bench -p vimbai_ledger_services --bench pagination`.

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
use vimbai_ledger_services::queries::pagination::page::page;
use vimbai_ledger_services::queries::{run, QueryRequest};

fn main() {
    let rows: Vec<Value> = (0..11)
        .map(|n| entry(&format!("e{n:02}"), "2026-03-02", "cash", "1"))
        .collect();
    let found = run(
        &journal(&rows),
        &QueryRequest::new(vec![Filter::Accounts(vec!["cash".into()])]),
        1,
    );
    let started = std::time::Instant::now();
    let mut seen = Vec::new();
    let mut cursor = None;
    let mut sizes = Vec::new();
    loop {
        let (taken, next) = page(&found.rows, "q", 1, cursor.as_ref(), 4);
        sizes.push(taken.len());
        seen.extend(taken.iter().map(|row| row.entry.clone()));
        match next {
            Some(more) => cursor = Some(more),
            None => break,
        }
    }
    let elapsed = started.elapsed();
    assert_eq!(sizes, vec![4, 4, 3]);
    let mut unique = seen.clone();
    unique.dedup();
    assert_eq!(unique.len(), 11);
    println!("11 entries read in pages of 4, 4 and 3 in {elapsed:?}; each once");
}
