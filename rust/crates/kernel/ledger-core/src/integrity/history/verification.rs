//! Verifying a Book's history from its start: continuous, each entry's bytes giving its commitment, and ending at a head that is then
//! reported with how many entries lead to it.

use vimbai_common::validation::WorkBudget;

use crate::canonicalisation::verification::verify_encoding;
use crate::foundation::errors::LedgerError;
use crate::integrity::digest::Digest;
use crate::integrity::hash_chains::chain_head::ChainHead;
use crate::integrity::hash_chains::Committed;
use crate::integrity::history::continuity::check_continuity;
use crate::model::entry::Entry;

pub fn verify_history(
    start: Digest,
    history: &[(Entry, Committed)],
    budget: &mut WorkBudget,
) -> Result<ChainHead, LedgerError> {
    check_continuity(start, history)?;
    for (entry, committed) in history {
        verify_encoding(entry, committed, budget)?;
    }
    Ok(ChainHead {
        entries: history.len() as u64,
        digest: history.last().map_or(start, |(_, one)| one.digest),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrity::genesis::genesis;
    use crate::integrity::hash_chains::commit_entry;
    use crate::tests::{budget, entry, line, scope};

    #[test]
    fn a_history_with_a_changed_entry_does_not_verify() {
        let make = |id: &str| {
            entry(
                "b",
                id,
                vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
            )
        };
        let start = genesis(&scope("b"), &mut budget()).unwrap();
        let first = commit_entry(&make("e1"), 1, start, &mut budget()).unwrap();
        let history = vec![(make("e1"), first.clone())];
        assert_eq!(
            verify_history(start, &history, &mut budget()),
            Ok(ChainHead {
                entries: 1,
                digest: first.digest
            })
        );
        let mut changed = history.clone();
        changed[0].0.description = Some("edited".into());
        assert!(verify_history(start, &changed, &mut budget()).is_err());
    }
}
