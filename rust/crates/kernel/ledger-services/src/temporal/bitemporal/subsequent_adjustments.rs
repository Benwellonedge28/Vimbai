//! Entries for a window recorded after a report on it was made: listed on their own, leaving the report as it was.

use crate::journal_read::journal_reader::{Journal, JournalRecord};
use crate::temporal::financial_window::FinancialWindow;

pub fn since<'a>(
    journal: &'a Journal,
    window: &FinancialWindow,
    reported_at: &str,
) -> Vec<&'a JournalRecord> {
    journal
        .posted
        .iter()
        .filter(|entry| window.holds(&entry.effective) && entry.recorded.as_str() > reported_at)
        .collect()
}
