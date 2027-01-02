//! What matching reversals to their originals costs. Run with `cargo bench -p vimbai-ledger-core --bench reversal_matching`. Of two equal
//! originals, a reversal naming the first matches only the first.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::time::Instant;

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
        scope: LedgerScope::book(BookId::new("b").expect("a Book")),
        effective: Some(read_date("2027-01-01").expect("a day")),
        recorded_at: "2027-01-01T09:00:00Z".to_owned(),
        description: None,
        reference: None,
        source_module: "bench".to_owned(),
        status: "posted".to_owned(),
        reverses: reverses.map(|one| EntryId::new(one).expect("an entry")),
        policy_revision: 1,
        lines,
    }
}

fn main() {
    let first = entry(
        "o1",
        vec![line("1", "cash", "10", "0"), line("2", "sales", "0", "10")],
        None,
    );
    let second = entry(
        "o2",
        vec![line("1", "cash", "10", "0"), line("2", "sales", "0", "10")],
        None,
    );
    let reversal = entry(
        "r1",
        vec![line("1", "cash", "0", "10"), line("2", "sales", "10", "0")],
        Some("o1"),
    );
    let started = Instant::now();
    for _ in 0..10_000 {
        assert_eq!(
            check_reversal(&reversal, Some(&first)),
            ReversalCheck::ExactMirror
        );
        assert_eq!(
            check_reversal(&reversal, Some(&second)),
            ReversalCheck::NotAMirror
        );
    }
    println!("20,000 reversal checks in {:?}", started.elapsed());
}
