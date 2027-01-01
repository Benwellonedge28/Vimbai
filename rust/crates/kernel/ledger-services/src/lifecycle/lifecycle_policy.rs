//! What a move needs beyond the state map: approval needs a reviewer other than the one who submitted, and posting needs the
//! ledger's receipt. Permission to act never stands in for the ledger's own checks.

use crate::lifecycle::state::State;

pub fn needs_receipt(to: State) -> bool {
    to == State::Posted
}

pub fn reviewer_may_approve(submitted_by: &str, reviewer: &str) -> bool {
    submitted_by != reviewer
}
