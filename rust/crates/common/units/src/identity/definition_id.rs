//! One edition of a definition.

use std::fmt;

use super::UnitId;
use crate::UnitError;

/// Written `imperial/gallon@1`. A record keeps this, so that a later definition never changes what was written before.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UnitDefinitionId {
    unit: UnitId,
    edition: u32,
}

impl UnitDefinitionId {
    pub fn new(unit: UnitId, edition: u32) -> Result<Self, UnitError> {
        if edition == 0 {
            return Err(UnitError::InvalidIdentifier(format!("{unit}@0")));
        }
        Ok(Self { unit, edition })
    }

    pub fn unit(&self) -> &UnitId {
        &self.unit
    }

    pub fn edition(&self) -> u32 {
        self.edition
    }
}

impl fmt::Display for UnitDefinitionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}@{}", self.unit, self.edition)
    }
}
