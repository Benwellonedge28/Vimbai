//! A reconciliation shown with its ties and unmatched rows, even when the totals agree.

use crate::reconciliation::result::ReconciliationOutcome;

pub fn open_items(outcome: &ReconciliationOutcome) -> usize {
    outcome.ambiguous.len() + outcome.unmatched.len() + outcome.unknown.len()
}
