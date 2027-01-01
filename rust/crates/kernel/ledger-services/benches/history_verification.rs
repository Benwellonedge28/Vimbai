//! What checking a thousand and one expected entries costs, with the last one missing and named. Run with `cargo bench -p vimbai_ledger_services --bench history_verification`.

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

use vimbai_ledger_services::financial_integrity::checks::record_completeness::check;
use vimbai_ledger_services::financial_integrity::evidence::Evidence;
use vimbai_ledger_services::financial_integrity::Status;
use vimbai_ledger_services::foundation::ServiceScope;

fn main() {
    let rows: Vec<Value> = (0..1000)
        .map(|n| entry(&format!("e{n}"), "2026-03-02", "cash", "1"))
        .collect();
    let mut evidence = Evidence::of_journal(
        ServiceScope::book("u", "b").expect("a scope"),
        1,
        journal(&rows),
        Default::default(),
    );
    evidence.expected_entries = Some((0..1001).map(|n| format!("e{n}")).collect());
    let started = std::time::Instant::now();
    let status = check(&evidence);
    let elapsed = started.elapsed();
    assert!(
        matches!(status, Status::Fail(ref found) if found.iter().any(|one| one.contains("e1000")))
    );
    println!(
        "1,000 of 1,001 expected entries checked in {elapsed:?}; the missing last one was named"
    );
}
