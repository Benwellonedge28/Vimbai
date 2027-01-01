//! An example of checking a checkpoint: a Book of three sales, checked against a checkpoint at the third, then with the third missing.
//! Run with `cargo run -p vimbai-ledger-core --example verify_checkpoint`. A checkpoint with no independent source is only untrusted.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;

use vimbai_common::temporal::read_date;
use vimbai_common::validation::{WorkBudget, WorkCost};
use vimbai_common::Money;
use vimbai_ledger_core::foundation::identifiers::{
    AccountId, BookId, EntryId, LineId, OperationId,
};
use vimbai_ledger_core::foundation::scope::LedgerScope;
use vimbai_ledger_core::integrity::checkpoints::{verify_checkpoint, Checkpoint, CheckpointResult};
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

fn main() {
    let scope = LedgerScope::book(BookId::new("shop").expect("a Book"));
    let mut before = genesis(&scope, &mut budget()).expect("a genesis");
    let mut history = Vec::new();
    for at in 1..=3u64 {
        let sale = Entry {
            id: EntryId::new(&format!("sale-{at}")).expect("an entry"),
            operation: OperationId::new(&format!("op-{at}")).expect("an operation"),
            scope: scope.clone(),
            effective: Some(read_date("2027-01-01").expect("a day")),
            recorded_at: "2027-01-01T09:00:00Z".to_owned(),
            description: None,
            reference: None,
            source_module: "example".to_owned(),
            status: "posted".to_owned(),
            reverses: None,
            policy_revision: 1,
            lines: vec![line("1", "cash", "10", "0"), line("2", "sales", "0", "10")],
        };
        let committed = commit_entry(&sale, at, before, &mut budget()).expect("stamped");
        before = committed.digest;
        history.push(committed.digest);
    }
    let mark = Checkpoint {
        scope: scope.clone(),
        sequence: 3,
        head: history[2],
    };
    let whole = verify_checkpoint(&scope, &mark, None, &history, &mut budget()).expect("checked");
    let short =
        verify_checkpoint(&scope, &mark, None, &history[..2], &mut budget()).expect("checked");
    println!("whole history: {whole:?}");
    println!("last entry missing: {short:?}");
    assert_eq!(
        whole,
        CheckpointResult::MatchesUntrusted {
            covered: 3,
            not_covered: 0
        }
    );
    assert_eq!(
        short,
        CheckpointResult::HistoryTooShort { held: 2, needed: 3 }
    );
}
