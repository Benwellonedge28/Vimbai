//! Who moves a document, in which Book, under which edition of the map.

use crate::lifecycle::actor_evidence::Actor;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransitionContext {
    pub book: String,
    pub actor: Actor,
    pub edition: u64,
}
