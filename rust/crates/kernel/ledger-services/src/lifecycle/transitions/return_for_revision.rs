//! Sending a document back to draft. The revision it was returned at is kept, and any approval of it lapses.

use crate::lifecycle::state::State;
use crate::lifecycle::transition::apply;
use crate::lifecycle::transition_result::Outcome;

pub fn send_back(revision: u64, seen: u64) -> Outcome {
    apply(State::PendingApproval, revision, State::Draft, seen, None)
}
