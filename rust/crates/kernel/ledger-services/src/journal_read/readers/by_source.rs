//! Entries written by a source module under its own reference. Two sources that describe themselves alike are still two.

use crate::journal_read::journal_reader::JournalRecord;
use crate::journal_read::source_reference::SourceRef;

pub fn from_source<'a>(entries: &'a [JournalRecord], source: &SourceRef) -> Vec<&'a JournalRecord> {
    entries
        .iter()
        .filter(|entry| entry.source == *source)
        .collect()
}
