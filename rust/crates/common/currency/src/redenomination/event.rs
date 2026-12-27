//! The change itself.

use vimbai_common::temporal::CivilDate;

use super::RedenominationRatio;
use crate::identity::CurrencyId;
use crate::provenance::SourceReference;
use crate::CurrencyError;

/// A dated legal event between two currencies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Redenomination {
    from: CurrencyId,
    to: CurrencyId,
    ratio: RedenominationRatio,
    effective: CivilDate,
    source: SourceReference,
}

impl Redenomination {
    pub fn new(
        from: CurrencyId,
        to: CurrencyId,
        ratio: RedenominationRatio,
        effective: CivilDate,
        source: SourceReference,
    ) -> Result<Self, CurrencyError> {
        if from == to {
            return Err(CurrencyError::InvalidRedenomination(from.to_string()));
        }
        Ok(Self {
            from,
            to,
            ratio,
            effective,
            source,
        })
    }

    pub fn from(&self) -> &CurrencyId {
        &self.from
    }

    pub fn to(&self) -> &CurrencyId {
        &self.to
    }

    pub fn ratio(&self) -> &RedenominationRatio {
        &self.ratio
    }

    /// The first day the new money counted.
    pub fn effective(&self) -> CivilDate {
        self.effective
    }

    pub fn source(&self) -> &SourceReference {
        &self.source
    }
}
