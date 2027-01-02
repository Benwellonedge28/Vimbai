//! What validating one journal of a thousand and four lines costs. Run with `cargo bench -p vimbai-ledger-core --bench compound_journals`.
//! Five hundred and two debits and five hundred and two credits balance exactly, and every line is kept.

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
    let mut lines = Vec::new();
    for n in 0..502 {
        lines.push(line(&format!("d{n}"), "expense", "1.000001", "0"));
        lines.push(line(&format!("c{n}"), "cash", "0", "1.000001"));
    }
    let journal = entry("big", lines);
    let started = std::time::Instant::now();
    vimbai_ledger_core::invariants::double_entry::compound_entries::check(&journal)
        .expect("it balances");
    println!(
        "1,004 lines checked in {:?}; all {} kept",
        started.elapsed(),
        journal.lines.len()
    );
    assert_eq!(journal.lines.len(), 1004);
}
