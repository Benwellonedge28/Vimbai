//! The document state machine as it shipped. A document's state is not a posting receipt.

pub use crate::state_machine::{
    allowed_from, create_document, get_document, history, transition, STATES,
};
