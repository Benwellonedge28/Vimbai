//! How an amount was given: a real amount, an explicit zero, nothing at all, unreadable text, or more places than the ledger keeps. Each
//! is told apart; none becomes zero by default.

use vimbai_common::Money;

use crate::monetary::amount_validation::is_plain_decimal;
use crate::monetary::precision::scale_constraints::within_journal_scale;

#[derive(Debug, PartialEq, Eq)]
pub enum GivenAmount {
    Amount(Money),
    Zero,
    Missing,
    Unreadable(String),
    TooManyPlaces(String),
}

pub fn read_amount(text: Option<&str>) -> GivenAmount {
    let Some(text) = text else {
        return GivenAmount::Missing;
    };
    if !is_plain_decimal(text) {
        return GivenAmount::Unreadable(text.to_owned());
    }
    match Money::parse(text) {
        Err(_) => GivenAmount::Unreadable(text.to_owned()),
        Ok(amount) if !within_journal_scale(&amount) => GivenAmount::TooManyPlaces(text.to_owned()),
        Ok(amount) if amount.is_zero() => GivenAmount::Zero,
        Ok(amount) => GivenAmount::Amount(amount),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_missing_unreadable_and_too_precise_are_all_different() {
        assert_eq!(read_amount(Some("0")), GivenAmount::Zero);
        assert_eq!(read_amount(None), GivenAmount::Missing);
        assert_eq!(
            read_amount(Some("ten")),
            GivenAmount::Unreadable("ten".into())
        );
        assert_eq!(
            read_amount(Some("1e3")),
            GivenAmount::Unreadable("1e3".into())
        );
        assert_eq!(
            read_amount(Some(" 5")),
            GivenAmount::Unreadable(" 5".into())
        );
        assert_eq!(
            read_amount(Some("-2.5")),
            GivenAmount::Amount(Money::parse("-2.5").unwrap())
        );
        assert_eq!(
            read_amount(Some("1.0000001")),
            GivenAmount::TooManyPlaces("1.0000001".into())
        );
        assert_eq!(
            read_amount(Some("1.000001")),
            GivenAmount::Amount(Money::parse("1.000001").unwrap())
        );
    }
}
