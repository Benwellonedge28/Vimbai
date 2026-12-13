//! Security checks on peers before the local replica accepts their submissions.

mod authentication_contract;
pub(crate) mod checkpoint_requirements;
pub(crate) mod conflict_evidence;
pub(crate) mod downgrade_protection;
pub(crate) mod payload_binding;
pub mod peer_requirements;
mod quarantine_requirements;
pub(crate) mod replay_requirements;
mod revoked_peer;
pub(crate) mod rollback_detection;
pub mod signature_requirements;
