//! A history holds together when each move starts where the one before ended and the map allowed it.

use crate::lifecycle::history::event::Event;
use crate::lifecycle::state::State;
use crate::lifecycle::state_catalogue::allowed_from;

pub fn breaks(events: &[Event]) -> Vec<u64> {
    let mut at = State::Draft;
    let mut found = Vec::new();
    for event in events {
        if event.from != at || !allowed_from(event.from.word()).contains(&event.to.word()) {
            found.push(event.sequence);
        }
        at = event.to;
    }
    found
}
