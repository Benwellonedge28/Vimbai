//! What was in effect on a business day, as known by a cut; both are given back with the answer.

use crate::journal_read::journal_reader::{Journal, JournalRecord};
use crate::temporal::recorded_time::known_by;

pub fn on<'a>(
    journal: &'a Journal,
    day: &str,
    cut: &'a str,
) -> (Vec<&'a JournalRecord>, (String, String)) {
    let found = journal
        .posted
        .iter()
        .filter(|entry| known_by(entry, cut) && entry.effective.as_str() <= day)
        .collect();
    (found, (day.to_owned(), cut.to_owned()))
}
