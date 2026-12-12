//! Temporal preconditions captured for a guarded write.

pub(crate) mod commit_preconditions;
pub(crate) mod revocation_epoch;
pub(crate) mod concurrent_revocation;
pub(crate) mod concurrent_policy_change;
pub(crate) mod policy_epoch;
pub(crate) mod concurrent_approval;
mod conflict_evidence;
pub(crate) mod contract;
mod decision_epoch;
pub(crate) mod duplicate_commit;
pub(crate) mod fencing;
pub(crate) mod stale_decision;
pub(crate) mod toctou;
mod verification;
