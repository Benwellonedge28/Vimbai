//! Merkle trees over a Book's commitments, under RFC 6962 with SHA-256. A tree adds to the hash chain and never replaces it.

pub mod construction;
pub mod incremental;
pub mod leaf;
pub mod node;
pub mod root;
pub mod verification;
