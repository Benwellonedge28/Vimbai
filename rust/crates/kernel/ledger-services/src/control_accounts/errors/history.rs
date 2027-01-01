//! A break's editions in the order they were recorded, the earliest first, with the recorded sequence breaking ties.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub sequence: u64,
    pub at: String,
    pub what: String,
}

pub fn in_order(mut events: Vec<Event>) -> Vec<Event> {
    events.sort_by(|one, two| one.at.cmp(&two.at).then(one.sequence.cmp(&two.sequence)));
    events
}
