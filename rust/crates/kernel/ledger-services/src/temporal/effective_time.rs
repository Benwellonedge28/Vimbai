//! The business day an entry is for, as the entry gives it. It is never taken from when the server saved it or the device's clock.

use crate::journal_read::journal_reader::JournalRecord;

pub fn of(entry: &JournalRecord) -> &str {
    &entry.effective
}
