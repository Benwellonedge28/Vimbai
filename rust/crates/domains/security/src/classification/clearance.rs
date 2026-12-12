//! A validated subject clearance, represented in the configured registry.

use vimbai_store::StoreError;

use super::{model::Classification, registry::ClassificationRegistry};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Clearance(Classification);

impl Clearance {
    pub fn new(
        registry: &ClassificationRegistry,
        classification: Classification,
    ) -> Result<Self, StoreError> {
        registry.validate(&classification)?;
        Ok(Self(classification))
    }

    pub fn classification(&self) -> &Classification {
        &self.0
    }
}
