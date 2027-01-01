//! What reading a month as known at two cuts costs, and that an entry recorded later appears only in the later one. Run with `cargo bench -p vimbai_ledger_services --bench temporal_queries`.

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

use vimbai_ledger_services::temporal::bitemporal::query::visible;
use vimbai_ledger_services::temporal::{FinancialWindow, TemporalRequest};

fn main() {
    let mut rows: Vec<Value> = (0..1000)
        .map(|n| entry(&format!("e{n}"), "2026-03-02", "cash", "1"))
        .collect();
    let mut late = entry("late", "2026-03-10", "cash", "1");
    late["created_at"] = "2026-05-02T09:00:00Z".into();
    rows.push(late);
    let journal = journal(&rows);
    let march = FinancialWindow {
        from: "2026-03-01".into(),
        until: "2026-04-01".into(),
    };
    let started = std::time::Instant::now();
    let april = visible(
        &journal,
        &TemporalRequest {
            effective: march.clone(),
            known_by: "2026-04-30T23:59:59Z".into(),
        },
    )
    .count();
    let june = visible(
        &journal,
        &TemporalRequest {
            effective: march,
            known_by: "2026-06-01T00:00:00Z".into(),
        },
    )
    .count();
    let elapsed = started.elapsed();
    assert_eq!((april, june), (1000, 1001));
    println!("March read as known in April and in June in {elapsed:?}; the entry recorded in May appears only in June");
}
