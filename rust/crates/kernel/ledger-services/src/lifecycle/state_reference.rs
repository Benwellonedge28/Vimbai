//! A document's state at one revision, with where the state came from.

use crate::lifecycle::state::State;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateAt {
    pub state: State,
    pub revision: u64,
    pub set_by: String,
}
