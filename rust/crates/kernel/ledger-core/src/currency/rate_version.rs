//! Which rate applies to a day: the latest one in effect on that day, as recorded by the latest edition. A rate that takes effect later
//! is never used for an earlier day, and earlier rates are kept.

use vimbai_common::temporal::CivilDate;

use crate::currency::rate_reference::RateRef;
use crate::currency::reference::CurrencyRef;
use crate::foundation::errors::LedgerError;

pub fn rate_on<'a>(
    rates: &'a [RateRef],
    from: &CurrencyRef,
    to: &CurrencyRef,
    day: CivilDate,
) -> Result<&'a RateRef, LedgerError> {
    rates
        .iter()
        .filter(|one| {
            one.from.same_currency(from) && one.to.same_currency(to) && one.effective <= day
        })
        .max_by_key(|one| (one.effective, one.recorded_edition))
        .ok_or(LedgerError::Unreadable {
            what: "a rate in effect on that day",
            said: day.to_string(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_common::Money;

    #[test]
    fn an_earlier_day_uses_the_rate_then_and_never_a_later_one() {
        let (usd, zwg) = (
            CurrencyRef::new("USD", 1).unwrap(),
            CurrencyRef::new("ZWG", 1).unwrap(),
        );
        let rate = |text: &str, month: u8, edition: u64| {
            RateRef::new(
                usd.clone(),
                zwg.clone(),
                Money::parse(text).unwrap(),
                "bank",
                CivilDate::new(2027, month, 1).unwrap(),
                edition,
            )
            .unwrap()
        };
        let rates = [rate("25", 1, 1), rate("25.5", 1, 2), rate("27", 3, 1)];
        let feb = CivilDate::new(2027, 2, 15).unwrap();
        assert_eq!(
            rate_on(&rates, &usd, &zwg, feb).unwrap().rate,
            Money::parse("25.5").unwrap()
        );
        let mar = CivilDate::new(2027, 3, 2).unwrap();
        assert_eq!(
            rate_on(&rates, &usd, &zwg, mar).unwrap().rate,
            Money::parse("27").unwrap()
        );
        assert!(rate_on(&rates, &usd, &zwg, CivilDate::new(2026, 12, 31).unwrap()).is_err());
    }
}
