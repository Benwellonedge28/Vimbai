//! Two balance snapshots of one Book for the integration tests: A taken after the first sale, B after the second. A does not hold the
//! second sale; B does.

use vimbai_ledger_core::balance_integrity::snapshot_contract::{
    advance, snapshot, BalanceSnapshot,
};
use vimbai_ledger_core::integrity::genesis::genesis;
use vimbai_ledger_core::integrity::hash_chains::commit_entry;

use super::checkpoints::budget;
use super::fixtures::{sale, scope};

pub fn a_and_b(book: &str) -> (BalanceSnapshot, BalanceSnapshot) {
    let start = genesis(&scope(book), &mut budget()).expect("a genesis");
    let first = sale(book, "snap-1", "op-snap-1", "10");
    let second = sale(book, "snap-2", "op-snap-2", "5");
    let one = commit_entry(&first, 1, start, &mut budget()).expect("committed");
    let two = commit_entry(&second, 2, one.digest, &mut budget()).expect("committed");
    let a = snapshot(&scope(book), &[(first, one)]).expect("a snapshot");
    let b = advance(a.clone(), &[(second, two)]).expect("moved on");
    (a, b)
}
