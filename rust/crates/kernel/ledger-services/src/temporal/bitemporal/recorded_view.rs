//! Entries in the order they were recorded, each with its own business day unchanged.

use crate::journal_read::journal_reader::{Journal, JournalRecord};

pub fn as_recorded(journal: &Journal) -> Vec<&JournalRecord> {
    let mut found: Vec<&JournalRecord> = journal.posted.iter().collect();
    found.sort_by(|one, two| {
        one.recorded
            .cmp(&two.recorded)
            .then(one.reference.id.cmp(&two.reference.id))
    });
    found
}
