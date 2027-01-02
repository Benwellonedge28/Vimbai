//! One move in a document's history. It records the state, not a payment.

use crate::lifecycle::state::State;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub sequence: u64,
    pub from: State,
    pub to: State,
    pub actor: String,
    pub note: String,
}
