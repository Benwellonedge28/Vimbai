//! Archiving a posted document. It is kept, with its history; archiving is neither deleting nor reversing.

use crate::lifecycle::state::State;
use crate::lifecycle::transition::apply;
use crate::lifecycle::transition_result::Outcome;

pub fn archive(revision: u64, seen: u64) -> Outcome {
    apply(State::Posted, revision, State::Archived, seen, None)
}
