//! An example of a balance snapshot checked against its entries: a sale of ten and a sale of five make fifteen in cash. Run with
//! `cargo run -p vimbai-ledger-core --example verify_financial_snapshot`. The same fifteen over only one of the entries is a coverage
//! mismatch, not a pass.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;

use vimbai_common::temporal::read_date;
use vimbai_common::validation::{WorkBudget, WorkCost};
use vimbai_common::Money;
use vimbai_ledger_core::balance_integrity::snapshot_contract::snapshot;
use vimbai_ledger_core::balance_integrity::verification::verify_snapshot;
use vimbai_ledger_core::foundation::identifiers::{
    AccountId, BookId, EntryId, LineId, OperationId,
};
use vimbai_ledger_core::foundation::scope::LedgerScope;
use vimbai_ledger_core::integrity::genesis::genesis;
use vimbai_ledger_core::integrity::hash_chains::commit_entry;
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

fn sale(id: &str, amount: &str) -> Entry {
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
        reverses: None,
        policy_revision: 1,
        lines: vec![
            line("1", "cash", amount, "0"),
            line("2", "sales", "0", amount),
        ],
    }
}

fn main() {
    let scope = LedgerScope::book(BookId::new("shop").expect("a Book"));
    let start = genesis(&scope, &mut budget()).expect("a genesis");
    let (ten, five) = (sale("sale-1", "10"), sale("sale-2", "5"));
    let first = commit_entry(&ten, 1, start, &mut budget()).expect("stamped");
    let second = commit_entry(&five, 2, first.digest, &mut budget()).expect("stamped");
    let history = vec![(ten, first), (five, second)];
    let kept = snapshot(&scope, &history).expect("a snapshot");
    println!(
        "snapshot over both sales: {:?}",
        verify_snapshot(&kept, &history)
    );
    println!(
        "snapshot over the first sale only: {:?}",
        verify_snapshot(&kept, &history[..1])
    );
    assert!(verify_snapshot(&kept, &history).is_ok());
    assert!(verify_snapshot(&kept, &history[..1]).is_err());
}
