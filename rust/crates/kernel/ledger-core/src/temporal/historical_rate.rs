//! Verifying a past conversion uses the rate recorded for that day as known then. Today's quote is never used to check an old entry.

pub use crate::currency::rate_version::rate_on;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::currency::rate_reference::RateRef;
    use crate::currency::reference::CurrencyRef;
    use vimbai_common::temporal::CivilDate;
    use vimbai_common::Money;

    #[test]
    fn an_old_entry_is_checked_at_its_own_days_rate_not_todays() {
        let (usd, zwg) = (
            CurrencyRef::new("USD", 1).unwrap(),
            CurrencyRef::new("ZWG", 1).unwrap(),
        );
        let rate = |text: &str, month| {
            RateRef::new(
                usd.clone(),
                zwg.clone(),
                Money::parse(text).unwrap(),
                "bank",
                CivilDate::new(2027, month, 1).unwrap(),
                1,
            )
            .unwrap()
        };
        let rates = [rate("25", 1), rate("30", 6)];
        let then = rate_on(&rates, &usd, &zwg, CivilDate::new(2027, 2, 1).unwrap()).unwrap();
        assert_eq!(then.rate, Money::parse("25").unwrap());
    }
}
