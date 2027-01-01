//! When an entry was recorded. An entry dated back to March but recorded in May was not known in April.

use crate::journal_read::journal_reader::JournalRecord;

pub fn of(entry: &JournalRecord) -> &str {
    &entry.recorded
}

pub fn known_by(entry: &JournalRecord, cut: &str) -> bool {
    !entry.recorded.is_empty() && entry.recorded.as_str() <= cut
}
