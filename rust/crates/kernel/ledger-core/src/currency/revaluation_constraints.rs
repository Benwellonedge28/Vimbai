//! Revaluing a balance held in another money: the difference between its value at the old rate and at the new one is a new, dated
//! amount. The original movements are never rewritten at the new rate.

use vimbai_common::Money;

use crate::currency::rate_reference::RateRef;
use crate::foundation::errors::LedgerError;

/// The gain (above zero) or loss (below) in the Book's money on `held`, in `old`'s money, moved from `old`'s rate to `new`'s.
pub fn revaluation(held: &Money, old: &RateRef, new: &RateRef) -> Result<Money, LedgerError> {
    if !old.from.same_currency(&new.from) || !old.to.same_currency(&new.to) {
        return Err(LedgerError::ScopeMismatch {
            expected: format!("{}/{}", old.from.code(), old.to.code()),
            found: format!("{}/{}", new.from.code(), new.to.code()),
        });
    }
    if new.effective < old.effective {
        return Err(LedgerError::IncomparableCut);
    }
    Ok(held.times(&new.rate).minus(&held.times(&old.rate)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::currency::reference::CurrencyRef;
    use vimbai_common::temporal::CivilDate;

    #[test]
    fn the_difference_is_a_new_amount_and_the_held_balance_is_unchanged() {
        let (usd, zwg) = (
            CurrencyRef::new("USD", 1).unwrap(),
            CurrencyRef::new("ZWG", 1).unwrap(),
        );
        let at = |rate: &str, month: u8| {
            RateRef::new(
                usd.clone(),
                zwg.clone(),
                Money::parse(rate).unwrap(),
                "bank",
                CivilDate::new(2027, month, 1).unwrap(),
                1,
            )
            .unwrap()
        };
        let held = Money::parse("100").unwrap();
        assert_eq!(
            revaluation(&held, &at("25", 1), &at("26.5", 2)).unwrap(),
            Money::parse("150").unwrap()
        );
        assert_eq!(held, Money::parse("100").unwrap());
        assert!(revaluation(&held, &at("26.5", 2), &at("25", 1)).is_err());
    }
}
