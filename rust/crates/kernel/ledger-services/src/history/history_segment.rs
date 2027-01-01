//! A stretch of history between two checkpoints, both named, so a later read can pick up exactly where this one stopped.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Segment {
    pub book: String,
    pub from_position: u64,
    pub to_position: u64,
    pub from_stamp: String,
    pub to_stamp: String,
}

impl Segment {
    pub fn follows(&self, earlier: &Segment) -> bool {
        self.book == earlier.book
            && self.from_position == earlier.to_position + 1
            && self.from_stamp == earlier.to_stamp
    }
}
