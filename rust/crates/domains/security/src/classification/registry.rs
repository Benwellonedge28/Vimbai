//! Resolve configured labels and compartments within a named version.

use std::collections::{BTreeMap, BTreeSet};

use vimbai_store::{read::refused, StoreError};

use super::{
    compartments::Compartment,
    hierarchy,
    model::{Classification, Definition},
    validation::{identifier, unknown},
};

/// Compatibility vocabulary used by existing policy simulations.
pub const CLEARANCE_LEVELS: [(&str, u32); 4] = [
    ("public", 0),
    ("internal", 1),
    ("confidential", 2),
    ("restricted", 3),
];

pub(crate) fn builtin_rank(label: &str) -> Option<u32> {
    CLEARANCE_LEVELS
        .iter()
        .find_map(|(name, rank)| (*name == label).then_some(*rank))
}

pub(crate) fn known_rank(label: &str) -> Result<u32, StoreError> {
    builtin_rank(label).ok_or_else(unknown)
}

#[derive(Clone, Debug)]
pub struct ClassificationRegistry {
    version: String,
    levels: BTreeMap<String, u32>,
    compartments: BTreeSet<Compartment>,
}

impl ClassificationRegistry {
    pub fn new(
        version: impl Into<String>,
        definitions: impl IntoIterator<Item = Definition>,
        compartments: impl IntoIterator<Item = Compartment>,
    ) -> Result<Self, StoreError> {
        let version = version.into();
        identifier(&version)?;
        Ok(Self {
            version,
            levels: hierarchy::ordered(definitions)?,
            compartments: compartments.into_iter().collect(),
        })
    }

    pub fn version(&self) -> &str {
        &self.version
    }

    pub fn validate(&self, value: &Classification) -> Result<u32, StoreError> {
        if value.registry_version != self.version {
            return Err(refused("classification registry version changed"));
        }
        if !value.compartments.is_subset(&self.compartments) {
            return Err(refused("unknown security classification compartment"));
        }
        self.levels.get(&value.label).copied().ok_or_else(unknown)
    }
}
