//! An example of validating a journal: ten debited and ten credited passes; ten against nine does not. Run with
//! `cargo run -p vimbai-ledger-core --example validate_journal`.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;

use vimbai_common::temporal::read_date;
use vimbai_common::Money;
use vimbai_ledger_core::foundation::identifiers::{
    AccountId, BookId, EntryId, LineId, OperationId,
};
use vimbai_ledger_core::foundation::scope::LedgerScope;
use vimbai_ledger_core::model::entry::Entry;
use vimbai_ledger_core::model::line::Line;

fn line(id: &str, account: &str, debit: &str, credit: &str) -> Line {
    Line {
        id: LineId::new(id).expect("a line"),
        account: AccountId::new(account).expect("an account"),
        debit: Money::parse(debit).expect("an amount"),
        credit: Money::parse(credit).expect("an amount"),
        currency: "USD".to_owned(),
        description: None,
        dimensions: BTreeMap::new(),
    }
}

fn entry(id: &str, lines: Vec<Line>) -> Entry {
    Entry {
        id: EntryId::new(id).expect("an entry"),
        operation: OperationId::new(&format!("op-{id}")).expect("an operation"),
        scope: LedgerScope::book(BookId::new("b").expect("a Book")),
        effective: Some(read_date("2027-01-01").expect("a day")),
        recorded_at: "2027-01-01T09:00:00Z".to_owned(),
        description: None,
        reference: None,
        source_module: "ledger-core".to_owned(),
        status: "posted".to_owned(),
        reverses: None,
        policy_revision: 1,
        lines,
    }
}

fn main() {
    let run = vimbai_ledger_core::validation::engine::run;
    let even = entry(
        "even",
        vec![line("1", "cash", "10", "0"), line("2", "sales", "0", "10")],
    );
    let short = entry(
        "short",
        vec![line("1", "cash", "10", "0"), line("2", "sales", "0", "9")],
    );
    println!("ten against ten: {:?}", run(&even));
    println!("ten against nine: {:?}", run(&short));
    assert!(run(&even).is_ok());
    assert!(run(&short).is_err());
}
