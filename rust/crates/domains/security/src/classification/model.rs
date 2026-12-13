//! Definitions and labels governed by one version of a classification registry.

use std::collections::BTreeSet;

use super::compartments::Compartment;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Definition {
    pub label: String,
    pub rank: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Classification {
    pub registry_version: String,
    pub label: String,
    pub compartments: BTreeSet<Compartment>,
}
