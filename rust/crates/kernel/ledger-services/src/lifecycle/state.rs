//! A document's state. Waiting for approval, approved and posted are different states, and a cancelled document was never reversed.

use crate::lifecycle::state_catalogue::STATES;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum State {
    Draft,
    PendingApproval,
    Approved,
    Posted,
    Cancelled,
    Archived,
}

impl State {
    pub fn of(word: &str) -> Option<Self> {
        let at = STATES.iter().position(|known| *known == word)?;
        Some(
            [
                State::Draft,
                State::PendingApproval,
                State::Approved,
                State::Posted,
                State::Cancelled,
                State::Archived,
            ][at],
        )
    }

    pub fn word(self) -> &'static str {
        STATES[self as usize]
    }

    pub fn terminal(self) -> bool {
        matches!(self, State::Cancelled | State::Archived)
    }
}
