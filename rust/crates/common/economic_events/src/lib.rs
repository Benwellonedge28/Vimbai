#![forbid(unsafe_code)]
//! What happened economically: a sale agreed, goods delivered, goods accepted, money received. An event says who took part, what moved,
//! when it happened and when it became known. It does not say how to record it: Accounting decides that, and the ledger keeps what was
//! posted. An event recorded is not an event posted, and a message delivered is not an event that happened.
//!
//! A missing amount is not zero. Money and goods are separate legs and are never added together without a valuation. A correction is a
//! new event that points at the one it corrects; the old one is kept, so the events can be read as they were known on any day.

mod error;

pub mod corrections;
pub mod effects;
pub mod events;
pub mod foundation;
pub mod historical;
pub mod identity;
pub mod measurements;
pub mod participants;
pub mod registry;
pub mod relationships;
pub mod resources;
pub mod temporal;

pub use error::EventError;

#[cfg(test)]
pub(crate) mod tests;
