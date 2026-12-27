#![forbid(unsafe_code)]
//! Which currencies there are, how exact each one is, when it was used, and what replaced it.
//!
//! It holds no amounts and no exchange rates, and it converts nothing. An unknown currency is an error here; it never becomes
//! another currency or two decimal places.

pub mod classification;
pub mod community;
pub mod custom;
pub mod definition;
pub mod denomination;
pub mod diagnostics;
pub mod digital;
pub mod discovery;
mod error;
pub mod historical;
pub mod identity;
pub mod interoperability;
pub mod issuing_authorities;
pub mod jurisdiction;
pub mod lifecycle;
pub mod localisation;
pub mod monetary_unions;
pub mod precision;
pub mod provenance;
pub mod redenomination;
pub mod registry;
pub mod standards;
pub mod updates;

pub use error::CurrencyError;
