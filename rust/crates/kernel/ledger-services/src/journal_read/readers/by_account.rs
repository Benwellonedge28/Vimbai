//! Entries that touch an account, by its number, in the Book's order.

use crate::journal_read::journal_reader::JournalRecord;

pub fn touching<'a>(entries: &'a [JournalRecord], account: &str) -> Vec<&'a JournalRecord> {
    entries
        .iter()
        .filter(|entry| entry.lines.iter().any(|line| line.account == account))
        .collect()
}
