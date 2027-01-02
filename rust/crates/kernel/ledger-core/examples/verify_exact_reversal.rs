//! An example of checking a reversal: ten dollars sold, then taken back whole. Run with
//! `cargo run -p vimbai-ledger-core --example verify_exact_reversal`. A reversal of the same amount that names another entry is not
//! accepted.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;

use vimbai_common::temporal::read_date;
use vimbai_common::Money;
use vimbai_ledger_core::corrections::reversal::verification::{check_reversal, ReversalCheck};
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

fn entry(id: &str, lines: Vec<Line>, reverses: Option<&str>) -> Entry {
    Entry {
        id: EntryId::new(id).expect("an entry"),
        operation: OperationId::new(&format!("op-{id}")).expect("an operation"),
        scope: LedgerScope::book(BookId::new("shop").expect("a Book")),
        effective: Some(read_date("2027-01-01").expect("a day")),
        recorded_at: "2027-01-01T09:00:00Z".to_owned(),
        description: None,
        reference: None,
        source_module: "example".to_owned(),
        status: "posted".to_owned(),
        reverses: reverses.map(|one| EntryId::new(one).expect("an entry")),
        policy_revision: 1,
        lines,
    }
}

fn main() {
    let sale = entry(
        "sale-1",
        vec![line("1", "cash", "10", "0"), line("2", "sales", "0", "10")],
        None,
    );
    let taken_back = entry(
        "rev-1",
        vec![line("1", "cash", "0", "10"), line("2", "sales", "10", "0")],
        Some("sale-1"),
    );
    let wrong_reference = entry(
        "rev-2",
        vec![line("1", "cash", "0", "10"), line("2", "sales", "10", "0")],
        Some("sale-9"),
    );
    println!(
        "reversal naming the sale: {:?}",
        check_reversal(&taken_back, Some(&sale))
    );
    println!(
        "same amount naming another entry: {:?}",
        check_reversal(&wrong_reference, Some(&sale))
    );
    assert_eq!(
        check_reversal(&taken_back, Some(&sale)),
        ReversalCheck::ExactMirror
    );
    assert_eq!(
        check_reversal(&wrong_reference, Some(&sale)),
        ReversalCheck::NotAMirror
    );
}
