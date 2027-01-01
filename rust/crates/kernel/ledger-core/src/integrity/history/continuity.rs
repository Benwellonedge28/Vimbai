//! A history is continuous when every entry is held once, in order, with none missing, each following the one before from the Book's
//! start. Checking only the last entry is not checking the history.

use crate::foundation::errors::LedgerError;
use crate::integrity::digest::Digest;
use crate::integrity::hash_chains::Committed;
use crate::integrity::history::duplicate_entries::check_no_duplicates;
use crate::integrity::history::missing_entries::missing_places;
use crate::integrity::history::ordering::check_order;
use crate::integrity::history::predecessor::check_predecessors;
use crate::model::entry::Entry;

pub fn check_continuity(start: Digest, history: &[(Entry, Committed)]) -> Result<(), LedgerError> {
    check_no_duplicates(history)?;
    let committed: Vec<Committed> = history.iter().map(|(_, one)| one.clone()).collect();
    check_order(&committed)?;
    if let Some(gap) = missing_places(&committed).first() {
        return Err(LedgerError::ChainBroken {
            sequence: *gap,
            why: "this place is missing".to_owned(),
        });
    }
    check_predecessors(start, &committed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrity::genesis::genesis;
    use crate::integrity::hash_chains::commit_entry;
    use crate::tests::{budget, entry, line, scope};

    #[test]
    fn a_history_from_genesis_is_continuous_and_one_starting_later_is_not() {
        let make = |id: &str| {
            entry(
                "b",
                id,
                vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
            )
        };
        let start = genesis(&scope("b"), &mut budget()).unwrap();
        let first = commit_entry(&make("e1"), 1, start, &mut budget()).unwrap();
        let second = commit_entry(&make("e2"), 2, first.digest, &mut budget()).unwrap();
        let whole = [(make("e1"), first.clone()), (make("e2"), second.clone())];
        assert!(check_continuity(start, &whole).is_ok());
        assert!(check_continuity(start, &whole[1..]).is_err());
    }
}
