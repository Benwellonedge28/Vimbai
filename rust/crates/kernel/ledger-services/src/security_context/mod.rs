//! Using the permissions the platform decides: which Books a caller may read, for what, which fields are hidden, and what an export
//! may hold. This grants nothing; it applies what it is given and fails closed.

pub mod access_evidence;
pub mod authorised_scope;
pub mod caller_reference;
pub mod cross_book_scope;
pub mod disclosure_scope;
pub mod evidence_binding;
pub mod export_scope;
pub mod field_visibility;
pub mod historical_access;
pub mod privileged_access_reference;
pub mod query_scope;
pub mod redaction;
pub mod verification;

pub use authorised_scope::AuthorisedScope;
pub use redaction::Shown;
