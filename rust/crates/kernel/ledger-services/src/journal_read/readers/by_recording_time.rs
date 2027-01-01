//! Entries as the store recorded them by a cut: the store's own recording time, never a date a client typed.

use vimbai_common::dates::on_or_before;

use crate::journal_read::journal_reader::JournalRecord;

pub fn recorded_by<'a>(entries: &'a [JournalRecord], cut: &str) -> Vec<&'a JournalRecord> {
    entries
        .iter()
        .filter(|entry| on_or_before(&entry.recorded, cut))
        .collect()
}
