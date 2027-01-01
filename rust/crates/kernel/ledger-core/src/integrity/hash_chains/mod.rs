//! Linking format 1 entries: each commits to the one before it, at its place in the Book's history.

pub mod entry_commitment;
pub mod verification;

pub use entry_commitment::{commit_entry, Committed};
pub use verification::{verify_chain, ChainVerified};
