//! Running the integrity checks where debits equal credits but an expected entry is missing: the run is not complete. Run with `cargo run -p vimbai_ledger_services --example verify_financial_integrity`.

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
use vimbai_ledger_services::financial_integrity::{run, IntegrityRequest};
use vimbai_ledger_services::foundation::ServiceScope;

fn main() {
    let mut evidence = Evidence::of_journal(
        ServiceScope::book("u", "b").expect("a scope"),
        1,
        journal(&[entry("e1", "2026-03-02", "cash", "5")]),
        ["cash".to_owned(), "sales".to_owned()]
            .into_iter()
            .collect(),
    );
    evidence.expected_entries = Some(vec!["e1".into(), "e0".into()]);
    let result = run(&IntegrityRequest::everything("b", 1), &evidence, "example");
    for (check, status) in &result.outcomes {
        println!("{}: {}", check.word(), status.word());
    }
    println!("grade earned: {:?}", result.achieved);
}
