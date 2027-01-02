//! What checking a very large balance costs, and that it stays exact. Run with `cargo bench -p vimbai-ledger-core --bench exact_validation`.
//! 12345678901234567890.0001 on both sides balances; a difference of 0.0001 does not.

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
    use vimbai_ledger_core::invariants::double_entry::check_double_entry;
    let big = "12345678901234567890.0001";
    let even = entry(
        "even",
        vec![line("1", "cash", big, "0"), line("2", "sales", "0", big)],
    );
    let off = entry(
        "off",
        vec![
            line("1", "cash", big, "0"),
            line("2", "sales", "0", "12345678901234567890"),
        ],
    );
    let started = std::time::Instant::now();
    for _ in 0..10_000 {
        assert!(check_double_entry(&even).is_ok());
        assert!(check_double_entry(&off).is_err());
    }
    println!(
        "20,000 checks of twenty-digit balances in {:?}",
        started.elapsed()
    );
}
