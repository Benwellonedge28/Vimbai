//! Checking stored bytes: encode the entry again at its place and compare with the commitment held. Bytes that come out different mean
//! the entry, its place or its predecessor changed.

use vimbai_common::validation::WorkBudget;

use crate::canonicalisation::journal_encoding::encode_journal;
use crate::foundation::errors::LedgerError;
use crate::integrity::digest::Digest;
use crate::integrity::hash_chains::Committed;
use crate::model::entry::Entry;

pub fn verify_encoding(
    entry: &Entry,
    committed: &Committed,
    budget: &mut WorkBudget,
) -> Result<(), LedgerError> {
    let bytes = encode_journal(
        entry,
        committed.sequence,
        &committed.predecessor.bytes,
        budget,
    )?;
    if Digest::of(&bytes) != committed.digest {
        return Err(LedgerError::ChainBroken {
            sequence: committed.sequence,
            why: "its bytes do not give the commitment held".to_owned(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrity::genesis::genesis;
    use crate::integrity::hash_chains::commit_entry;
    use crate::tests::{budget, entry, line, scope};

    #[test]
    fn an_entry_changed_after_its_stamp_does_not_verify() {
        let one = entry(
            "b",
            "e1",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let start = genesis(&scope("b"), &mut budget()).unwrap();
        let committed = commit_entry(&one, 1, start, &mut budget()).unwrap();
        assert!(verify_encoding(&one, &committed, &mut budget()).is_ok());
        let mut changed = one.clone();
        changed.description = Some("edited".into());
        assert!(verify_encoding(&changed, &committed, &mut budget()).is_err());
    }
}
