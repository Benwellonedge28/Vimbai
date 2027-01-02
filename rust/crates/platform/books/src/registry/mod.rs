//! The Book type registry: which profiles exist, which a deployment offers, and how a legacy Book is mapped to one. There
//! is one registry; a Book is never registered twice under two systems.

pub mod activation;
pub mod compatibility;
pub mod definitions;
pub mod dependencies;
pub mod deprecation;
pub mod discovery;
pub mod migration;
pub mod namespaces;
pub mod registration;
pub mod resolution;
pub mod validation;
pub mod versioning;
