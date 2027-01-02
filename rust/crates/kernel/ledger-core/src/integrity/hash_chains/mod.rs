//! Linking format 1 entries: each commits to the one before it, at its place in the Book's history.

pub mod chain_head;
pub mod chain_segment;
pub mod entry_commitment;
pub mod legacy;
pub mod stored_journal;
pub mod verification;
pub mod versioned_chain;

pub use entry_commitment::{commit_entry, Committed};
pub use verification::{verify_chain, ChainVerified};
