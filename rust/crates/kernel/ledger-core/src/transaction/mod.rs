//! One request, one effect: the same operation sent twice is posted once.

pub mod dependencies;
pub mod envelope;
pub mod idempotency;
pub mod identity;
pub mod lifecycle;
pub mod ordering;
pub mod provenance;
pub mod receipt;
