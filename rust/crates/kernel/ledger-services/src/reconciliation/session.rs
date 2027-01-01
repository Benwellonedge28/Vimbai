//! Where a reconciliation stands. It is complete only when every part of the range has been examined.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionState {
    Started,
    Working,
    NeedsReview,
    Complete,
    Unknown,
}

pub fn state(examined_all: bool, ties_open: usize, started: bool) -> SessionState {
    match (started, examined_all, ties_open) {
        (false, _, _) => SessionState::Unknown,
        (true, false, 0) => SessionState::Working,
        (true, false, _) => SessionState::Working,
        (true, true, 0) => SessionState::Complete,
        (true, true, _) => SessionState::NeedsReview,
    }
}
