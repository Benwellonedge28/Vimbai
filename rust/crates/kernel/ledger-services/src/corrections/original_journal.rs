//! The original entry as it was posted, lines and all, whatever corrects it later.

use crate::journal_read::journal_reader::JournalRecord;

pub fn find<'a>(journal: &'a [JournalRecord], id: &str) -> Option<&'a JournalRecord> {
    journal.iter().find(|entry| entry.reference.id == id)
}
