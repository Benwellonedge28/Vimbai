//! A record of a conversion: the amount as entered, the rate used with its source and day, and the result. The record is checked: the
//! result must be the entered amount times the rate, exactly.

use crate::currency::amount_binding::BoundAmount;
use crate::currency::rate_reference::RateRef;
use crate::foundation::errors::LedgerError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConversionEvidence {
    pub entered: BoundAmount,
    pub rate: RateRef,
    pub result: BoundAmount,
}

impl ConversionEvidence {
    pub fn new(
        entered: BoundAmount,
        rate: RateRef,
        result: BoundAmount,
    ) -> Result<Self, LedgerError> {
        let right_monies =
            entered.currency.same_currency(&rate.from) && result.currency.same_currency(&rate.to);
        if !right_monies || entered.amount.times(&rate.rate) != result.amount {
            return Err(LedgerError::CoverageMismatch);
        }
        Ok(Self {
            entered,
            rate,
            result,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::currency::amount_binding::Basis;
    use crate::currency::reference::CurrencyRef;
    use vimbai_common::temporal::CivilDate;
    use vimbai_common::Money;

    #[test]
    fn a_conversion_record_whose_result_is_not_amount_times_rate_is_refused() {
        let (usd, zwg) = (
            CurrencyRef::new("USD", 1).unwrap(),
            CurrencyRef::new("ZWG", 1).unwrap(),
        );
        let rate = RateRef::new(
            usd.clone(),
            zwg.clone(),
            Money::parse("26.5").unwrap(),
            "bank",
            CivilDate::new(2027, 1, 1).unwrap(),
            1,
        )
        .unwrap();
        let amount = |text: &str, currency: &CurrencyRef, basis| BoundAmount {
            amount: Money::parse(text).unwrap(),
            currency: currency.clone(),
            basis,
        };
        let entered = amount("2", &usd, Basis::Transaction);
        assert!(ConversionEvidence::new(
            entered.clone(),
            rate.clone(),
            amount("53", &zwg, Basis::Functional)
        )
        .is_ok());
        assert!(
            ConversionEvidence::new(entered, rate, amount("52", &zwg, Basis::Functional)).is_err()
        );
    }
}
