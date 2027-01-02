//! An example of checking a short history: a sale and a later correction, stamped one after the other, verified from the Book's start.
//! Run with `cargo run -p vimbai-ledger-core --example verify_journal_history`. Both entries stay as they are, each with its own id.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;

use vimbai_common::temporal::read_date;
use vimbai_common::validation::{WorkBudget, WorkCost};
use vimbai_common::Money;
use vimbai_ledger_core::foundation::identifiers::{
    AccountId, BookId, EntryId, LineId, OperationId,
};
use vimbai_ledger_core::foundation::scope::LedgerScope;
use vimbai_ledger_core::integrity::genesis::genesis;
use vimbai_ledger_core::integrity::hash_chains::commit_entry;
use vimbai_ledger_core::integrity::history::verification::verify_history;
use vimbai_ledger_core::model::entry::Entry;
use vimbai_ledger_core::model::line::Line;

fn budget() -> WorkBudget {
    WorkBudget::new(WorkCost {
        work: 10_000_000,
        bytes: 100_000_000,
    })
}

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

fn entry(id: &str, day: &str, lines: Vec<Line>) -> Entry {
    Entry {
        id: EntryId::new(id).expect("an entry"),
        operation: OperationId::new(&format!("op-{id}")).expect("an operation"),
        scope: LedgerScope::book(BookId::new("shop").expect("a Book")),
        effective: Some(read_date(day).expect("a day")),
        recorded_at: format!("{day}T09:00:00Z"),
        description: None,
        reference: None,
        source_module: "example".to_owned(),
        status: "posted".to_owned(),
        reverses: None,
        policy_revision: 1,
        lines,
    }
}

fn main() {
    let scope = LedgerScope::book(BookId::new("shop").expect("a Book"));
    let start = genesis(&scope, &mut budget()).expect("a genesis");
    let sale = entry(
        "sale-1",
        "2027-01-10",
        vec![line("1", "cash", "10", "0"), line("2", "sales", "0", "10")],
    );
    let correction = entry(
        "fix-1",
        "2027-02-03",
        vec![line("1", "sales", "2", "0"), line("2", "cash", "0", "2")],
    );
    let first = commit_entry(&sale, 1, start, &mut budget()).expect("stamped");
    let second = commit_entry(&correction, 2, first.digest, &mut budget()).expect("stamped");
    let history = [(sale, first), (correction, second)];
    let head = verify_history(start, &history, &mut budget()).expect("the history verifies");
    println!(
        "verified {} entries; head {}",
        head.entries,
        head.digest.hex()
    );
    assert_eq!(history[0].0.id.as_str(), "sale-1");
    assert_eq!(history[1].0.id.as_str(), "fix-1");
}
