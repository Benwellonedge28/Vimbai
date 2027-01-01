//! An entry's header: its Book and id, the day it counts, where it sits in the record, and how many lines it has. The header and the
//! lines must agree before anything else is read.

use vimbai_common::temporal::CivilDate;

use crate::foundation::errors::LedgerError;
use crate::invariants::identity::journal_identity::JournalIdentity;
use crate::model::entry::Entry;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    pub identity: JournalIdentity,
    pub effective: CivilDate,
    pub recorded_at: String,
    pub line_count: usize,
}

pub fn header_of(entry: &Entry) -> Result<Header, LedgerError> {
    Ok(Header {
        identity: JournalIdentity {
            book: entry.scope.book.clone(),
            entry: entry.id.clone(),
        },
        effective: entry.effective.ok_or(LedgerError::NoDay)?,
        recorded_at: entry.recorded_at.clone(),
        line_count: entry.lines.len(),
    })
}

pub fn check_membership(header: &Header, entry: &Entry) -> Result<(), LedgerError> {
    if header.line_count != entry.lines.len() {
        return Err(LedgerError::CoverageMismatch);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn a_header_that_counts_other_lines_than_the_entry_has_is_refused() {
        let one = entry(
            "b",
            "e",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let mut head = header_of(&one).unwrap();
        assert!(check_membership(&head, &one).is_ok());
        head.line_count = 3;
        assert!(check_membership(&head, &one).is_err());
        let mut undated = one.clone();
        undated.effective = None;
        assert_eq!(header_of(&undated), Err(LedgerError::NoDay));
    }
}
