//! Moves in the order of their sequence, not the times written in their notes.

use crate::lifecycle::history::event::Event;

pub fn in_order(mut events: Vec<Event>) -> Vec<Event> {
    events.sort_by_key(|event| event.sequence);
    events
}
