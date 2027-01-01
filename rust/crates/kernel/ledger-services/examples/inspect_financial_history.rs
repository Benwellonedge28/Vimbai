//! An original of 20 and a later correction of 3: the original stays 20 as it was known. Run with `cargo run -p vimbai_ledger_services --example inspect_financial_history`.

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
use vimbai_ledger_services::corrections::historical_impact::of;
use vimbai_ledger_services::temporal::bitemporal::as_known_at::known;

fn main() {
    let mut fix = entry("fix", "2026-03-02", "cash", "3");
    fix["created_at"] = "2026-04-10T09:00:00Z".into();
    let journal = journal(&[entry("e1", "2026-03-02", "cash", "20"), fix]);
    println!(
        "as known on 1 April: {} entries",
        known(&journal, "2026-04-01T00:00:00Z").len()
    );
    let impact = of(
        &Money::parse("20").expect("an amount"),
        &Money::parse("3").expect("an amount"),
    );
    println!(
        "the original stays {} as known; restated it is {}",
        impact.as_known.to_every_place(),
        impact.restated.to_every_place()
    );
}
