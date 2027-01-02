//! Whether an operation is new, a repeat of one posted, or the same operation with other content.

pub mod conflicting_reuse;
pub mod duplicate_equivalence;
pub mod operation_identity;
pub mod payload_binding;
pub mod receipt_binding;

pub use duplicate_equivalence::{admit, content_digest, Admission};
