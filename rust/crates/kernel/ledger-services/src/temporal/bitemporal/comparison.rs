//! Two views of the same window at two cuts: the entries the later one has and the earlier one lacked.

use crate::journal_read::journal_reader::{Journal, JournalRecord};
use crate::temporal::bitemporal::query::visible;
use crate::temporal::request::TemporalRequest;

pub fn added<'a>(
    journal: &'a Journal,
    earlier: &'a TemporalRequest,
    later: &'a TemporalRequest,
) -> Vec<&'a JournalRecord> {
    let before: Vec<&str> = visible(journal, earlier)
        .map(|entry| entry.reference.id.as_str())
        .collect();
    visible(journal, later)
        .filter(|entry| !before.contains(&entry.reference.id.as_str()))
        .collect()
}
