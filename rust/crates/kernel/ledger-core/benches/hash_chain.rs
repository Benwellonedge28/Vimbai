//! What walking a history of a thousand and one entries costs. Run with `cargo bench -p vimbai-ledger-core --bench hash_chain`. The whole
//! history verifies; with one entry taken out it does not.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::time::Instant;

use vimbai_common::temporal::read_date;
use vimbai_common::validation::{WorkBudget, WorkCost};
use vimbai_common::Money;
use vimbai_ledger_core::foundation::identifiers::{
    AccountId, BookId, EntryId, LineId, OperationId,
};
use vimbai_ledger_core::foundation::scope::LedgerScope;
use vimbai_ledger_core::integrity::genesis::genesis;
use vimbai_ledger_core::integrity::hash_chains::commit_entry;
use vimbai_ledger_core::integrity::history::continuity::check_continuity;
use vimbai_ledger_core::model::entry::Entry;
use vimbai_ledger_core::model::line::Line;

fn budget() -> WorkBudget {
    WorkBudget::new(WorkCost {
        work: u64::MAX / 2,
        bytes: u64::MAX / 2,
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

fn main() {
    let scope = LedgerScope::book(BookId::new("b").expect("a Book"));
    let start = genesis(&scope, &mut budget()).expect("a genesis");
    let mut history = Vec::new();
    let mut before = start;
    for n in 1..=1001u64 {
        let entry = Entry {
            id: EntryId::new(&format!("e{n}")).expect("an entry"),
            operation: OperationId::new(&format!("op{n}")).expect("an operation"),
            scope: scope.clone(),
            effective: Some(read_date("2027-01-01").expect("a day")),
            recorded_at: "2027-01-01T09:00:00Z".to_owned(),
            description: None,
            reference: None,
            source_module: "bench".to_owned(),
            status: "posted".to_owned(),
            reverses: None,
            policy_revision: 1,
            lines: vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        };
        let committed = commit_entry(&entry, n, before, &mut budget()).expect("a commitment");
        before = committed.digest;
        history.push((entry, committed));
    }
    let started = Instant::now();
    check_continuity(start, &history).expect("the whole history is continuous");
    let walked = started.elapsed();
    history.remove(500);
    assert!(
        check_continuity(start, &history).is_err(),
        "a history with one entry out must not verify"
    );
    println!("1,001 entries walked in {walked:?}; with one removed the walk fails");
}
