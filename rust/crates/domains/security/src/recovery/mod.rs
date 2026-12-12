//! Verify and stage recovery without writing into a running Book.

pub mod activation;
pub mod authorisation;
pub mod degraded_operation;
pub(crate) mod fail_secure;
pub(crate) mod failure_model;
pub(crate) mod key_requirements;
pub mod policy_requirements;
pub mod recovery_policy;
pub mod backup_requirements;
pub mod evidence;
pub(crate) mod identity_requirements;
pub(crate) mod device_requirements;
pub(crate) mod ledger_requirements;
pub mod restoration_verification;
