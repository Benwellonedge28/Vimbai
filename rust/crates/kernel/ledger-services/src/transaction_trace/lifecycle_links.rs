//! A document's moves linked to the trace with where each came from. Reaching posted in the workflow is not, by itself, a posting.

use crate::lifecycle::history::event::Event;

pub fn moves(events: &[Event]) -> Vec<String> {
    events
        .iter()
        .map(|event| {
            format!(
                "{} to {} by {}",
                event.from.word(),
                event.to.word(),
                event.actor
            )
        })
        .collect()
}
