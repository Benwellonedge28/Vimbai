//! How a move came out: applied, refused because the document moved on, refused outright, or not known. Applied says nothing of money.

use crate::lifecycle::state::State;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Applied {
        from: State,
        to: State,
        revision: u64,
    },
    Stale {
        now: u64,
    },
    Denied(String),
    Uncertain(String),
}
