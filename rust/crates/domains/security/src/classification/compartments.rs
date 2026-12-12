//! Compartments scope access independently of rank.

use std::collections::BTreeSet;

use vimbai_store::StoreError;

use super::validation::identifier;

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Compartment(String);

impl Compartment {
    pub fn new(id: impl Into<String>) -> Result<Self, StoreError> {
        let id = id.into();
        identifier(&id)?;
        Ok(Self(id))
    }

    pub fn id(&self) -> &str {
        &self.0
    }
}

pub(crate) fn covers(held: &BTreeSet<Compartment>, required: &BTreeSet<Compartment>) -> bool {
    required.is_subset(held)
}
