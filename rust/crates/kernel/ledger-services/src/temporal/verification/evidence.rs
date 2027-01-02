//! The entries an answer about time rests on, by id, so the answer can be traced.

use crate::journal_read::journal_reader::JournalRecord;

pub fn ids(entries: &[&JournalRecord]) -> Vec<String> {
    entries
        .iter()
        .map(|entry| entry.reference.id.clone())
        .collect()
}
