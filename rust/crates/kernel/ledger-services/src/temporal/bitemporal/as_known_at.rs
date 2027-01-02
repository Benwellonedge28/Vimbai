//! Everything recorded by a cut, whatever day it is for.

use crate::journal_read::journal_reader::{Journal, JournalRecord};
use crate::temporal::recorded_time::known_by;

pub fn known<'a>(journal: &'a Journal, cut: &str) -> Vec<&'a JournalRecord> {
    journal
        .posted
        .iter()
        .filter(|entry| known_by(entry, cut))
        .collect()
}
