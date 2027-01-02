//! A published exchange rate with where it came from and the day it applies to. With no rate there is no conversion: one unit is never
//! assumed to be worth one unit of another money.

use vimbai_common::temporal::CivilDate;
use vimbai_common::Money;

use crate::currency::reference::CurrencyRef;
use crate::foundation::errors::LedgerError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RateRef {
    pub from: CurrencyRef,
    pub to: CurrencyRef,
    /// Units of `to` for one unit of `from`.
    pub rate: Money,
    pub source: String,
    pub effective: CivilDate,
    /// The edition under which this rate was recorded; a later correction has a later edition.
    pub recorded_edition: u64,
}

impl RateRef {
    pub fn new(
        from: CurrencyRef,
        to: CurrencyRef,
        rate: Money,
        source: &str,
        effective: CivilDate,
        recorded_edition: u64,
    ) -> Result<Self, LedgerError> {
        if rate.is_zero() || rate.is_negative() || source.trim().is_empty() {
            return Err(LedgerError::Unreadable {
                what: "a rate above zero with its source",
                said: source.to_owned(),
            });
        }
        Ok(Self {
            from,
            to,
            rate,
            source: source.to_owned(),
            effective,
            recorded_edition,
        })
    }
}

/// The rate to use, or a refusal: no rate given means no conversion.
pub fn required(rate: Option<&RateRef>) -> Result<&RateRef, LedgerError> {
    rate.ok_or(LedgerError::Unreadable {
        what: "an exchange rate",
        said: "none given".to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rate_needs_a_source_and_a_value_above_zero_and_no_rate_is_no_conversion() {
        let usd = CurrencyRef::new("USD", 1).unwrap();
        let zwg = CurrencyRef::new("ZWG", 1).unwrap();
        let day = CivilDate::new(2027, 1, 1).unwrap();
        assert!(RateRef::new(
            usd.clone(),
            zwg.clone(),
            Money::parse("26.5").unwrap(),
            "central bank",
            day,
            1
        )
        .is_ok());
        assert!(RateRef::new(
            usd.clone(),
            zwg.clone(),
            Money::zero(),
            "central bank",
            day,
            1
        )
        .is_err());
        assert!(RateRef::new(usd, zwg, Money::parse("26.5").unwrap(), " ", day, 1).is_err());
        assert!(required(None).is_err());
    }
}
