//! The posted entries, each whole. Drafts are not shown as posted.

use crate::journal_read::journal_reader::{Journal, JournalRecord};

pub fn posted(journal: &Journal) -> &[JournalRecord] {
    &journal.posted
}
