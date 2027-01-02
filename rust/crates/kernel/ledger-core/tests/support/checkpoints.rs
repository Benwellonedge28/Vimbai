//! Histories and checkpoints for the integration tests: a Book of three sales with its commitments in order, and the same with the last
//! one missing.

use vimbai_common::validation::{WorkBudget, WorkCost};
use vimbai_ledger_core::integrity::checkpoints::Checkpoint;
use vimbai_ledger_core::integrity::digest::Digest;
use vimbai_ledger_core::integrity::genesis::genesis;
use vimbai_ledger_core::integrity::hash_chains::commit_entry;

use super::fixtures::{sale, scope};

pub fn budget() -> WorkBudget {
    WorkBudget::new(WorkCost {
        work: 10_000_000,
        bytes: 100_000_000,
    })
}

/// The commitments of three sales in `book`, the first at position 1.
pub fn three_sales(book: &str) -> Vec<Digest> {
    let mut before = genesis(&scope(book), &mut budget()).expect("a genesis");
    (1..=3u64)
        .map(|at| {
            let entry = sale(book, &format!("s{at}"), &format!("op-s{at}"), "10");
            let committed = commit_entry(&entry, at, before, &mut budget()).expect("a commitment");
            before = committed.digest;
            committed.digest
        })
        .collect()
}

pub fn at(book: &str, sequence: u64, history: &[Digest]) -> Checkpoint {
    Checkpoint {
        scope: scope(book),
        sequence,
        head: history[(sequence - 1) as usize],
    }
}
