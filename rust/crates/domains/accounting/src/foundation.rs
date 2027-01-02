//! The accounting vocabulary every other module reuses. Nothing here routes by Book profile or domain name. Two domains
//! sending the same reference and amount for two different facts keep two identities.

pub mod accounting_basis;
pub mod capabilities;
pub mod context;
pub mod effective_time;
pub mod evidence_reference;
pub mod identifiers;
pub mod outcomes;
pub mod policy_reference;
pub mod reporting_scope;
