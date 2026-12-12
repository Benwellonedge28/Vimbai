//! Prepare the approval evidence that must accompany a journal commit.

pub(crate) mod decision_freshness;
pub mod evidence_contract;
pub mod fencing_contract;
pub(crate) mod policy_epoch;
mod preconditions;
mod revocation_epoch;
