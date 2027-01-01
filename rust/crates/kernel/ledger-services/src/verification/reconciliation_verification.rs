//! A reconciliation verified: every row placed and no tie left for the grade asked.

use crate::reconciliation::result::ReconciliationOutcome;
use crate::verification::result::Outcome;

pub fn verify(outcome: &ReconciliationOutcome, ties_allowed: bool) -> Outcome {
    if !outcome.unknown.is_empty() {
        return Outcome::Unavailable(format!(
            "{} rows could not be settled either way",
            outcome.unknown.len()
        ));
    }
    if !ties_allowed && !outcome.ambiguous.is_empty() {
        return Outcome::Fail(format!(
            "{} rows are waiting for a person to choose",
            outcome.ambiguous.len()
        ));
    }
    Outcome::Pass
}
