//! What running every integrity check over a thousand and one entries costs, and that equal counts with a different id fail. Run with `cargo bench -p vimbai_ledger_services --bench integrity_scanning`.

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

use vimbai_ledger_services::financial_integrity::evidence::Evidence;
use vimbai_ledger_services::financial_integrity::{run, Check, IntegrityRequest, Status};
use vimbai_ledger_services::foundation::ServiceScope;

fn main() {
    let rows: Vec<Value> = (0..1001)
        .map(|n| entry(&format!("e{n}"), "2026-03-02", "cash", "7.25"))
        .collect();
    let mut evidence = Evidence::of_journal(
        ServiceScope::book("u", "b").expect("a scope"),
        1,
        journal(&rows),
        ["cash".to_owned(), "sales".to_owned()]
            .into_iter()
            .collect(),
    );
    let mut expected: Vec<String> = (0..1001).map(|n| format!("e{n}")).collect();
    expected[7] = "other".into();
    evidence.expected_entries = Some(expected);
    let started = std::time::Instant::now();
    let result = run(&IntegrityRequest::everything("b", 1), &evidence, "bench");
    let elapsed = started.elapsed();
    assert!(
        matches!(result.outcomes[&Check::RecordCompleteness], Status::Fail(_)),
        "the same count with another id is not the same records"
    );
    println!("1,001 entries scanned by every check in {elapsed:?}; a swapped id was caught though the counts agree");
}
