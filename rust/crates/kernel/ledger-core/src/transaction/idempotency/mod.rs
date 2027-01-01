//! Whether an operation is new, a repeat of one posted, or the same operation with other content.

pub mod duplicate_equivalence;
pub mod operation_identity;

pub use duplicate_equivalence::{admit, content_digest, Admission};
