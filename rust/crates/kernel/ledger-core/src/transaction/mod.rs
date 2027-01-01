//! One request, one effect: the same operation sent twice is posted once.

pub mod atomic_group;
pub mod dependencies;
pub mod envelope;
pub mod idempotency;
pub mod identity;
pub mod lifecycle;
pub mod ordering;
pub mod outcome;
pub mod provenance;
pub mod receipt;
pub mod transition_constraints;
pub mod verification;
