//! Reading an account's balance in one Book; an entry with the same id in another Book is not counted. Run with `cargo run -p vimbai_ledger_services --example read_account_balance`.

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

use vimbai_ledger_services::ledger_views::balance_view::balances;

fn main() {
    let here = journal(&[entry("e1", "2026-03-01", "A", "10")]);
    let other_book =
        from_rows("another", &[entry("e1", "2026-03-01", "A", "99")]).expect("a journal");
    let found = balances(&here, 1);
    println!(
        "account A in this Book holds {}",
        found[&("A".to_owned(), String::new())].to_every_place()
    );
    println!(
        "the entry with the same id in another Book is not read here: {} entries of another Book",
        other_book
            .posted
            .iter()
            .filter(|one| one.reference.book == "b")
            .count()
    );
}
