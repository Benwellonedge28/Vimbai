//! Policy and access-attempt compatibility at existing Book security entry points.

pub(crate) mod clearance_mapping;
pub(crate) mod evidence_migration;
pub(crate) mod legacy_attempt;
pub mod legacy_evaluation;
pub(crate) mod legacy_policy;
pub mod policy_migration;
pub(crate) mod response_shapes;
#[cfg(test)]
mod verification;
pub mod version_negotiation;
