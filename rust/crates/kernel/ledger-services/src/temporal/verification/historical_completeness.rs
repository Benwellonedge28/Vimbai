//! An answer as of a cut is complete only when every entry recorded by then carries a recorded time; one without cannot be placed.

use crate::foundation::completeness::Completeness;
use crate::journal_read::journal_reader::Journal;

pub fn of(journal: &Journal) -> Completeness {
    if journal
        .posted
        .iter()
        .all(|entry| !entry.recorded.is_empty())
    {
        Completeness::Complete
    } else {
        Completeness::Partial
    }
}
