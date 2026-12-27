//! One note or coin.

use std::fmt;

use vimbai_common::temporal::CivilDate;
use vimbai_common::Money;

use crate::definition::EffectivePeriod;
use crate::identity::CurrencyId;
use crate::provenance::SourceReference;
use crate::CurrencyError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DenominationKind {
    Banknote,
    Coin,
}

impl DenominationKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Banknote => "banknote",
            Self::Coin => "coin",
        }
    }
}

/// A currency, a kind, a value and a series are together one denomination: the ten of 2012 and the ten of 2025 are two.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Denomination {
    pub currency: CurrencyId,
    pub kind: DenominationKind,
    pub face: Money,
    /// What tells it from another of the same value, such as the year it was first issued. Empty when only one is recorded.
    pub series: String,
    /// The days it is accepted as money.
    pub accepted: EffectivePeriod,
    /// The last day new ones were issued. It may be accepted long after. `None` when they still are, or it is not recorded.
    pub last_issued: Option<CivilDate>,
    pub source: SourceReference,
}

impl Denomination {
    /// Refuses a value of nothing or less.
    pub fn check(&self) -> Result<(), CurrencyError> {
        if self.face.is_zero() || self.face.is_negative() {
            return Err(CurrencyError::InvalidDenomination(self.to_string()));
        }
        Ok(())
    }
}

/// `iso4217/EUR banknote 500.00`, with the series after it when there is one.
impl fmt::Display for Denomination {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let face = self.face.to_every_place();
        write!(f, "{} {} {face}", self.currency, self.kind.as_str())?;
        if self.series.is_empty() {
            return Ok(());
        }
        write!(f, " {}", self.series)
    }
}
