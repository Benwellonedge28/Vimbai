//! After a move, the document's state and its history agree: the last event names the state the document is in.

use crate::lifecycle::history::event::Event;
use crate::lifecycle::state::State;

pub fn agree(state: State, history: &[Event]) -> bool {
    history.last().is_none_or(|last| last.to == state)
}
