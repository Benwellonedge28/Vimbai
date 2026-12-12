//! Prepare the approval evidence that must accompany a journal commit.

pub mod evidence_contract;
mod preconditions;
pub(crate) mod decision_freshness;
pub(crate) mod policy_epoch;
mod revocation_epoch;
pub mod fencing_contract;
