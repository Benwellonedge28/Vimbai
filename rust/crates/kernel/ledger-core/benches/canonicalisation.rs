//! What encoding entries costs, and that it is stable. Run with `cargo bench -p vimbai-ledger-core --bench canonicalisation`. The same
//! entry encodes to the same bytes every time; swapping two lines gives different bytes.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::time::Instant;

use vimbai_common::temporal::read_date;
use vimbai_common::validation::{WorkBudget, WorkCost};
use vimbai_common::Money;
use vimbai_ledger_core::canonicalisation::journal_encoding::encode_journal;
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

fn budget() -> WorkBudget {
    WorkBudget::new(WorkCost {
        work: u64::MAX / 2,
        bytes: u64::MAX / 2,
    })
}

fn main() {
    let entry = Entry {
        id: EntryId::new("e1").expect("an entry"),
        operation: OperationId::new("op-1").expect("an operation"),
        scope: LedgerScope::book(BookId::new("b").expect("a Book")),
        effective: Some(read_date("2027-01-01").expect("a day")),
        recorded_at: "2027-01-01T09:00:00Z".to_owned(),
        description: None,
        reference: None,
        source_module: "bench".to_owned(),
        status: "posted".to_owned(),
        reverses: None,
        policy_revision: 1,
        lines: vec![line("1", "cash", "10", "0"), line("2", "sales", "0", "10")],
    };
    let first = encode_journal(&entry, 1, &[0; 32], &mut budget()).expect("bytes");
    let started = Instant::now();
    for _ in 0..10_000 {
        assert_eq!(
            encode_journal(&entry, 1, &[0; 32], &mut budget()).expect("bytes"),
            first
        );
    }
    let mut swapped = entry.clone();
    swapped.lines.reverse();
    assert_ne!(
        encode_journal(&swapped, 1, &[0; 32], &mut budget()).expect("bytes"),
        first
    );
    println!(
        "10,000 identical encodings of a two-line entry in {:?}",
        started.elapsed()
    );
}
