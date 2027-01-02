//! Rebuilding a history in a place of its own, then checking it before anyone accepts it: every entry is there once, in order, linked and
//! giving its commitment. The rebuild is accepted by a person, not by the check.

use vimbai_common::validation::WorkBudget;

use crate::foundation::errors::LedgerError;
use crate::integrity::digest::Digest;
use crate::integrity::hash_chains::chain_head::ChainHead;
use crate::integrity::hash_chains::Committed;
use crate::integrity::history::verification::verify_history;
use crate::model::entry::Entry;

#[derive(Debug, PartialEq, Eq)]
pub struct ReadyForReview {
    pub head: ChainHead,
    pub accepted: bool,
}

pub fn check_rebuild(
    start: Digest,
    rebuilt: &[(Entry, Committed)],
    budget: &mut WorkBudget,
) -> Result<ReadyForReview, LedgerError> {
    Ok(ReadyForReview {
        head: verify_history(start, rebuilt, budget)?,
        accepted: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrity::genesis::genesis;
    use crate::integrity::hash_chains::commit_entry;
    use crate::tests::{budget, entry, line, scope};

    #[test]
    fn a_rebuilt_history_that_checks_still_waits_for_acceptance() {
        let one = entry(
            "b",
            "e1",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let start = genesis(&scope("b"), &mut budget()).unwrap();
        let committed = commit_entry(&one, 1, start, &mut budget()).unwrap();
        let ready = check_rebuild(start, &[(one, committed)], &mut budget()).unwrap();
        assert!(!ready.accepted);
        assert_eq!(ready.head.entries, 1);
    }
}
