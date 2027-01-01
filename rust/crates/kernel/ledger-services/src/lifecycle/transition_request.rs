//! A move asked for: the document, the state wanted, the revision the caller saw, and the key a retry carries.

use crate::lifecycle::state::State;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransitionRequest {
    pub document: String,
    pub to: State,
    pub seen_revision: u64,
    pub key: String,
}
