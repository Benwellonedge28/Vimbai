//! Security checks on peers before the local replica accepts their submissions.

mod authentication_contract;
pub mod peer_requirements;
mod revoked_peer;
mod quarantine_requirements;
pub(crate) mod checkpoint_requirements;
pub(crate) mod replay_requirements;
pub(crate) mod payload_binding;
pub mod signature_requirements;
pub(crate) mod conflict_evidence;
pub(crate) mod downgrade_protection;
pub(crate) mod rollback_detection;
