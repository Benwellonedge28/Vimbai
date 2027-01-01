//! What adding a thousand and one one-cent entries costs, and that the total is exact. Run with `cargo bench -p vimbai_ledger_services --bench balance_aggregation`.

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

use vimbai_common::Money;
use vimbai_ledger_services::queries::aggregation::exact_totals::by_currency;
use vimbai_ledger_services::queries::{run, QueryRequest};

fn main() {
    let rows: Vec<Value> = (0..1001)
        .map(|n| entry(&format!("e{n}"), "2026-03-02", "cash", "0.01"))
        .collect();
    let journal = journal(&rows);
    let started = std::time::Instant::now();
    let totals = by_currency(&run(&journal, &QueryRequest::new(vec![]), 1).rows);
    let elapsed = started.elapsed();
    assert_eq!(totals[""].0, Money::parse("10.01").expect("an amount"));
    println!("1,001 cent entries totalled exactly to 10.01 in {elapsed:?}");
}
