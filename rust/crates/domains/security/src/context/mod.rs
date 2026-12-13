//! Typed Book security context and bindings for verified ingress.
//!
//! The application owns the authentication and admission boundary. These values
//! carry its verified facts and cannot themselves authorise a financial mutation.

pub mod action;
pub mod actor;
pub mod authentication_evidence;
pub mod book;
pub mod builder;
pub mod device_evidence;
pub mod network_evidence;
pub mod organisation;
pub mod policy_snapshot;
pub mod provenance;
pub mod resource;
pub mod subject;
pub mod transaction_context;
mod validation;
