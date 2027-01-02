//! Security around Books: the access context of a request, guards on reads, policies on containers, exports and imports,
//! key access, rotation and revocation, protection against downgrades and rollbacks, staging, sensitive metadata and
//! tenant boundaries. Each takes the owning service's answer as it comes and never infers a permission of its own.

pub mod access_context;
pub mod authorization_guard;
pub mod container_policy;
pub mod downgrade_protection;
pub mod evidence;
pub mod export_policy;
pub mod import_policy;
pub mod key_access;
pub mod key_revocation;
pub mod key_rotation;
pub mod rollback_protection;
pub mod secure_staging;
pub mod sensitive_metadata;
pub mod tenant_boundary;
pub mod untrusted_container;
