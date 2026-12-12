//! Contracts the operation owner applies before committing effects.

pub mod integration;
pub mod operation_binding;
pub(crate) mod revocation;
pub(crate) mod contract;
pub(crate) mod decision_binding;
pub(crate) mod resource_binding;
pub(crate) mod freshness;
pub(crate) mod field_disclosure;
pub(crate) mod record_disclosure;
pub(crate) mod obligations;
pub(crate) mod preconditions;
