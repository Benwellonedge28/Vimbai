//! The ledger as known at a recorded cut, with later corrections left out.

use crate::journal_read::journal_reader::{Journal, JournalRecord};
use crate::temporal::bitemporal::as_known_at::known;

pub fn as_known<'a>(journal: &'a Journal, cut: &str) -> Vec<&'a JournalRecord> {
    known(journal, cut)
}
