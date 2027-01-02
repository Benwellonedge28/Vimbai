//! Commitments to what was posted, and the history that links them. Format 1 commits the Book, currency, dimensions and each line's
//! identity; the chain already written stays verifiable through `crate::hash_chain`.

pub mod algorithm_reference;
pub mod algorithm_version;
pub mod checkpoints;
pub mod commitment;
pub mod contract;
pub mod digest;
pub mod genesis;
pub mod hash_chains;
pub mod history;
pub mod merkle;
pub mod privacy_proofs;
pub mod proofs;

pub use digest::Digest;
