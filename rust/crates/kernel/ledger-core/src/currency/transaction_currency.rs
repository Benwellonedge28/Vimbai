//! The money an amount was entered in stays with it. Converting it gives a second amount beside the first, never a replacement.

use crate::currency::amount_binding::{Basis, BoundAmount};
use crate::currency::rate_reference::RateRef;
use crate::foundation::errors::LedgerError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Valued {
    pub entered: BoundAmount,
    pub converted: BoundAmount,
}

/// `entered` converted at `rate` onto `basis`, keeping `entered` as it was.
pub fn convert(entered: &BoundAmount, rate: &RateRef, basis: Basis) -> Result<Valued, LedgerError> {
    if !entered.currency.same_currency(&rate.from) {
        return Err(LedgerError::ScopeMismatch {
            expected: rate.from.code().to_owned(),
            found: entered.currency.code().to_owned(),
        });
    }
    Ok(Valued {
        entered: entered.clone(),
        converted: BoundAmount {
            amount: entered.amount.times(&rate.rate),
            currency: rate.to.clone(),
            basis,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::currency::reference::CurrencyRef;
    use vimbai_common::temporal::CivilDate;
    use vimbai_common::Money;

    #[test]
    fn converting_keeps_the_entered_amount_and_refuses_a_rate_from_another_money() {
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
        let entered = BoundAmount {
            amount: Money::parse("2").unwrap(),
            currency: usd,
            basis: Basis::Transaction,
        };
        let valued = convert(&entered, &rate, Basis::Functional).unwrap();
        assert_eq!(valued.entered, entered);
        assert_eq!(valued.converted.amount, Money::parse("53").unwrap());
        assert_eq!(valued.converted.currency.code(), "ZWG");
        let in_zwg = BoundAmount {
            currency: zwg,
            ..entered
        };
        assert!(convert(&in_zwg, &rate, Basis::Functional).is_err());
    }
}
