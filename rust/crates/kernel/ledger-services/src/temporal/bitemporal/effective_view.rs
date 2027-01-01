//! The changes in effect in a window, as known by the cut. A correction recorded after the cut is not shown.

use crate::journal_read::journal_reader::{Journal, JournalRecord};
use crate::temporal::bitemporal::query::visible;
use crate::temporal::request::TemporalRequest;

pub fn changes<'a>(journal: &'a Journal, asked: &'a TemporalRequest) -> Vec<&'a JournalRecord> {
    visible(journal, asked).collect()
}
