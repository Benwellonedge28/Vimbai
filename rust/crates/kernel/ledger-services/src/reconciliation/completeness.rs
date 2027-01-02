//! Every row expected has a disposition: matched, or named as unmatched or ambiguous. Equal row counts are not enough.

use crate::reconciliation::result::ReconciliationOutcome;

pub fn every_row_placed(expected: &[&str], outcome: &ReconciliationOutcome) -> bool {
    expected.iter().all(|id| outcome.placed(id))
}
