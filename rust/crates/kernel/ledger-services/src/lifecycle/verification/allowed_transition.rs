//! The map allows the move.

use crate::lifecycle::state::State;
use crate::lifecycle::state_catalogue::allowed_from;

pub fn allowed(from: State, to: State) -> bool {
    allowed_from(from.word()).contains(&to.word())
}
