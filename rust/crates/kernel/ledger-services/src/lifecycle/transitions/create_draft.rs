//! A new document starts as a draft, whatever state it arrives claiming. Nothing is posted.

use crate::lifecycle::state::State;

pub fn start() -> (State, u64) {
    (State::Draft, 1)
}
