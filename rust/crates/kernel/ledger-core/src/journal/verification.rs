//! Checking a journal at one point in its record: every entry is in its Book, balances, is whole, and the history holding them is
//! continuous. The answer names the point it was checked at.

use crate::foundation::errors::LedgerError;
use crate::foundation::scope::LedgerScope;
use crate::integrity::digest::Digest;
use crate::integrity::hash_chains::Committed;
use crate::integrity::history::continuity::check_continuity;
use crate::invariants::double_entry::check_double_entry;
use crate::model::entry::Entry;

#[derive(Debug, PartialEq, Eq)]
pub struct JournalChecked {
    pub through: u64,
    pub entries: usize,
}

pub fn verify_journal(
    book: &LedgerScope,
    start: Digest,
    history: &[(Entry, Committed)],
) -> Result<JournalChecked, LedgerError> {
    for (entry, _) in history {
        book.require(&entry.scope)?;
        check_double_entry(entry)?;
    }
    check_continuity(start, history)?;
    Ok(JournalChecked {
        through: history.last().map_or(0, |(_, one)| one.sequence),
        entries: history.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrity::genesis::genesis;
    use crate::integrity::hash_chains::commit_entry;
    use crate::tests::{budget, entry, line, scope};

    #[test]
    fn a_journal_is_checked_through_its_last_place_or_refused() {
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
        let history = [(make("e1"), first), (make("e2"), second)];
        assert_eq!(
            verify_journal(&scope("b"), start, &history),
            Ok(JournalChecked {
                through: 2,
                entries: 2
            })
        );
        assert!(verify_journal(&scope("c"), start, &history).is_err());
    }
}
