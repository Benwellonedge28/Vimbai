//! A document's history has no broken moves.

use crate::lifecycle::history::event::Event;
use crate::lifecycle::history::verification::breaks;

pub fn continuous(events: &[Event]) -> bool {
    breaks(events).is_empty()
}
