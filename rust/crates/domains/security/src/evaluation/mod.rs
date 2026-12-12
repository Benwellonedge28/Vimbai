//! Compose scoped policy authorities for protected decisions and support Book policy simulation.

mod adapters;
mod applicable_policies;
mod combining;
mod conditions;
mod decision;
mod determinism;
mod default_deny;
pub(crate) mod engine;
mod explanation;
mod indeterminate;
mod obligations;
mod request;

pub use crate::compatibility::legacy_evaluation::evaluate_access;
pub use applicable_policies::{AuthoritySnapshot, BookRule, EvaluationBudget};
pub use decision::{DecisionReason, ProtectedDecision, Verdict};
pub use determinism::DecisionOutcome;
pub use engine::{evaluate_protected, simulate_admitted, simulate_all_applicable};
pub use obligations::Obligation;
pub use request::ProtectedRequest;
pub(crate) use adapters::tenancy::authority_namespace;
