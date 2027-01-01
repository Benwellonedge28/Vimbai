//! A history holds each entry once and each position once. An id or a position seen twice is reported with where it happened.

use std::collections::BTreeSet;

use crate::foundation::errors::LedgerError;
use crate::integrity::hash_chains::Committed;
use crate::model::entry::Entry;

pub fn check_no_duplicates(history: &[(Entry, Committed)]) -> Result<(), LedgerError> {
    let mut ids = BTreeSet::new();
    let mut places = BTreeSet::new();
    for (entry, committed) in history {
        if !ids.insert(entry.id.clone()) {
            return Err(LedgerError::DuplicateEntry {
                entry: entry.id.to_string(),
            });
        }
        if !places.insert(committed.sequence) {
            return Err(LedgerError::ChainBroken {
                sequence: committed.sequence,
                why: "two entries hold this place".to_owned(),
            });
        }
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
    fn an_entry_held_twice_is_found() {
        let one = entry(
            "b",
            "e1",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let start = genesis(&scope("b"), &mut budget()).unwrap();
        let first = commit_entry(&one, 1, start, &mut budget()).unwrap();
        let again = commit_entry(&one, 2, first.digest, &mut budget()).unwrap();
        assert!(check_no_duplicates(&[(one.clone(), first.clone())]).is_ok());
        assert_eq!(
            check_no_duplicates(&[(one.clone(), first.clone()), (one.clone(), again)]),
            Err(LedgerError::DuplicateEntry { entry: "e1".into() })
        );
        let other = entry("b", "e2", one.lines.clone());
        assert!(check_no_duplicates(&[(one, first.clone()), (other, first)]).is_err());
    }
}
