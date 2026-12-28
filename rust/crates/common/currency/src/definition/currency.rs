//! The definition.

use super::EffectivePeriod;
use crate::classification::CurrencyClass;
use crate::identity::{AlphabeticCode, CurrencyDefinitionId, CurrencyId, NumericCode};
use crate::precision::MinorUnits;
use crate::provenance::SourceReference;
use crate::CurrencyError;

/// One currency as one source describes it. What is not known says so; nothing is filled in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CurrencyDefinition {
    pub id: CurrencyDefinitionId,
    pub code: AlphabeticCode,
    /// `None` when it has none or it is not recorded here.
    pub numeric: Option<NumericCode>,
    pub name: String,
    pub class: CurrencyClass,
    pub minor_units: MinorUnits,
    pub period: EffectivePeriod,
    pub source: SourceReference,
}

impl CurrencyDefinition {
    pub fn currency(&self) -> &CurrencyId {
        self.id.currency()
    }

    /// The decimal places, or an error that names the currency. There is no default.
    pub fn places(&self) -> Result<i64, CurrencyError> {
        self.minor_units
            .places()
            .ok_or_else(|| CurrencyError::UnknownPrecision(self.code.to_string()))
    }

    /// Checks what the types cannot.
    pub fn check(&self) -> Result<(), CurrencyError> {
        if self.name.trim().is_empty() {
            return Err(CurrencyError::InvalidDefinition(self.code.to_string()));
        }
        Ok(())
    }
}
