//! An entry and what happened to it later: reversals and replacements are separate entries that point back to it.

use crate::journal_read::journal_reader::JournalRecord;

pub fn later_of<'a>(
    entry: &str,
    journal: &'a [JournalRecord],
    points_back: impl Fn(&JournalRecord) -> Option<&str>,
) -> Vec<&'a JournalRecord> {
    journal
        .iter()
        .filter(|other| points_back(other) == Some(entry))
        .collect()
}
