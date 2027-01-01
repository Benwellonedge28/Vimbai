//! A row with no partner: unmatched when the whole range was read, otherwise not yet known.

use crate::reconciliation::result::ReconciliationOutcome;

pub fn place(outcome: &mut ReconciliationOutcome, id: &str, range_read_whole: bool) {
    if range_read_whole {
        outcome.unmatched.push(id.to_owned());
    } else {
        outcome.unknown.push(id.to_owned());
    }
}
