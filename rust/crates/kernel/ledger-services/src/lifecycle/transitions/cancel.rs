//! Cancelling a document that never reached the ledger. A posted document is corrected by a reversal, not cancelled.

use crate::lifecycle::state::State;
use crate::lifecycle::transition::apply;
use crate::lifecycle::transition_result::Outcome;

pub fn cancel(from: State, revision: u64, seen: u64) -> Outcome {
    if from == State::Posted {
        return Outcome::Denied("a posted document is taken back by reversing its entry".into());
    }
    apply(from, revision, State::Cancelled, seen, None)
}
