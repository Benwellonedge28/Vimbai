//! An account's position as known at a cut: 10 before the cut, and the 2 recorded after it left out. Run with `cargo run -p vimbai_ledger_services --example query_historical_position`.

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

use vimbai_ledger_services::temporal::historical_position::position;
use vimbai_ledger_services::temporal::{FinancialWindow, TemporalRequest};

fn main() {
    let mut later = entry("e2", "2026-03-20", "cash", "2");
    later["created_at"] = "2026-04-05T09:00:00Z".into();
    let journal = journal(&[entry("e1", "2026-03-02", "cash", "10"), later]);
    let march = FinancialWindow {
        from: "2026-03-01".into(),
        until: "2026-04-01".into(),
    };
    let at_a = TemporalRequest {
        effective: march,
        known_by: "2026-04-01T00:00:00Z".into(),
    };
    println!(
        "account cash as known on 1 April: {}",
        position(&journal, "cash", &at_a).to_every_place()
    );
}
