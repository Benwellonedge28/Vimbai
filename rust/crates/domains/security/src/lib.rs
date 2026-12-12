#![forbid(unsafe_code)]
//! Security services.
//!
//! * *zero-trust-data-service* ([`zero_trust`]): the access policies a Book sets and every decision taken against
//!   them, kept as a record so an access question can be answered after the fact.
//!
//! The service keeps its records on the store, scoped to the caller and the Book, and is safe Rust by construction.

pub mod access_evidence;
pub mod approvals;
pub mod book_security;
pub mod classification;
pub mod compatibility;
pub mod compliance;
pub mod concurrency_security;
pub mod context;
pub mod cryptographic_policy;
pub mod data_protection;
pub mod delegation;
pub mod diagnostics;
pub mod enforcement;
pub mod evaluation;
pub mod foundation;
pub mod key_policy;
pub mod incident_response;
pub mod ledger_security;
pub mod monetary_security;
pub mod offline_security;
pub mod obligations;
pub mod organisation_security;
pub mod policies;
pub mod resource_security;
pub mod recovery;
pub mod risk;
pub mod quarantine;
pub mod synchronisation_security;
pub mod transaction_security;
pub mod verification;
pub mod zero_trust;
