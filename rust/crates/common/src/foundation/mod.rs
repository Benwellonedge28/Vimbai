//! What kind of thing a value is, which edition of its meaning applies, and what an implementation says it can do.

mod capabilities;
mod invariants;
mod semantics;
mod types;

pub use capabilities::{require_capability, CapabilityId, CapabilitySet};
pub use invariants::{check_invariant, Finding, InvariantEvidence};
pub use semantics::{validate_semantics, SemanticEdition};
pub use types::{validate_type_identity, Name, TypeDescriptor};
