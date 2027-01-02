//! The move was made by someone signed in to this Book.

use crate::lifecycle::actor_evidence::Actor;

pub fn signed_in(actor: &Actor) -> bool {
    !actor.signed_in.trim().is_empty()
}
