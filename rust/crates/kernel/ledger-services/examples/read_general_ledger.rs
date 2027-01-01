//! Reading the general ledger, and saying so when fewer entries came back than were expected. Run with `cargo run -p vimbai_ledger_services --example read_general_ledger`.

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

use vimbai_ledger_services::foundation::results::Grade;
use vimbai_ledger_services::journal_read::completeness::of_entries;
use vimbai_ledger_services::ledger_views::general_ledger_view::general_ledger;
use vimbai_ledger_services::ledger_views::view_request::ViewRequest;
use vimbai_ledger_services::queries::QueryRequest;

fn main() {
    let journal = journal(&[
        entry("e1", "2026-03-01", "cash", "5"),
        entry("e2", "2026-03-02", "cash", "7"),
    ]);
    let view = general_ledger(
        &journal,
        &ViewRequest {
            query: QueryRequest::new(vec![]),
            grade: Grade::Complete,
        },
        1,
    );
    for row in &view.value {
        println!(
            "{} {} line {} account {} debit {} credit {}",
            row.day,
            row.entry,
            row.line,
            row.account,
            row.debit.to_every_place(),
            row.credit.to_every_place()
        );
    }
    let expected = ["e1", "e2", "e3"];
    let coverage = of_entries(Some(&expected), &journal.posted);
    println!(
        "three entries were expected and two were read: {:?}",
        coverage.completeness
    );
}
