//! What a writer must show about the state it read. The store enforces it; the kernel states the rule.

pub mod compare_and_swap;
pub mod concurrent_period_closure;
pub mod concurrent_reversal;
pub mod conflict;
pub mod conflict_classification;
pub mod expected_state;
pub mod fencing;
pub mod isolation_requirements;
pub mod preconditions;
pub mod read_dependencies;
pub mod retry_equivalence;
pub mod serialisation_requirements;
pub mod snapshot_binding;
pub mod stale_validation;
pub mod state_version;
pub mod verification;
pub mod write_effects;
