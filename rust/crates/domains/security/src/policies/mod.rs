//! Book policy lifecycle using the existing policy head and revision records.

mod identifiers;
pub mod inheritance;
pub mod lifecycle;
pub(crate) mod model;
pub mod queries;
pub mod registry;
pub mod repositories;
mod scope;
pub mod simulation;
pub(crate) mod validation;
pub mod versioning;
