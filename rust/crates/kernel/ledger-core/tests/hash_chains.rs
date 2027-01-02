//! Chains across the public face: a segment verified after a trusted point is verified only for that segment, and does not stand for the
//! whole history.

#![forbid(unsafe_code)]

mod support;

use support::fixtures::{sale, scope};
use vimbai_common::validation::{WorkBudget, WorkCost};
use vimbai_ledger_core::integrity::genesis::genesis;
use vimbai_ledger_core::integrity::hash_chains::chain_segment::check_segment;
use vimbai_ledger_core::integrity::hash_chains::commit_entry;
use vimbai_ledger_core::integrity::history::continuity::check_continuity;

fn budget() -> WorkBudget {
    WorkBudget::new(WorkCost {
        work: 10_000_000,
        bytes: 100_000_000,
    })
}

#[test]
fn a_verified_segment_is_not_a_verified_history() {
    let start = genesis(&scope("b"), &mut budget()).expect("a genesis");
    let one = sale("b", "e1", "op-1", "5");
    let two = sale("b", "e2", "op-2", "6");
    let first = commit_entry(&one, 1, start, &mut budget()).expect("committed");
    let second = commit_entry(&two, 2, first.digest, &mut budget()).expect("committed");
    assert!(check_segment(1, first.digest, std::slice::from_ref(&second)).is_ok());
    assert!(check_continuity(start, &[(two, second)]).is_err());
}
