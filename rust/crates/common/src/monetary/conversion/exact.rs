//! Between an amount and a whole number of its smallest units, such as cents.

use bigdecimal::num_bigint::BigInt;
use bigdecimal::num_traits::One;

use crate::errors::{CommonError, ConversionError};
use crate::numeric::decimal::{multiply_decimal, Decimal};
use crate::numeric::integer::exact_integer;
use crate::numeric::precision::Scale;
use crate::validation::WorkBudget;
use crate::Money;

/// The amount in units of `places` decimal places: 12.34 at two places is 1234. An amount that needs more places is refused.
pub fn to_minor_units(
    amount: &Money,
    places: Scale,
    budget: &mut WorkBudget,
) -> Result<BigInt, CommonError> {
    let units_in_one = Decimal::from_parts(BigInt::one(), Scale::WHOLE.minus(places)?);
    let units = multiply_decimal(&Decimal::from_money(amount)?, &units_in_one, budget)?;
    exact_integer(&units, budget).map_err(|error| match error {
        CommonError::Resource(_) => error,
        _ => ConversionError::Inexact.into(),
    })
}

/// The amount that a number of units makes: 1234 at two places is 12.34.
pub fn from_minor_units(units: BigInt, places: Scale) -> Money {
    Decimal::from_parts(units, places).into_money()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validation::WorkCost;

    fn units(amount: &str, places: i32) -> Result<String, CommonError> {
        let mut budget = WorkBudget::new(WorkCost {
            work: 100_000,
            bytes: 100_000,
        });
        let amount = Money::parse(amount).expect("an amount");
        to_minor_units(&amount, Scale::new(places), &mut budget).map(|units| units.to_string())
    }

    #[test]
    fn cents_are_counted_exactly_or_not_at_all() {
        assert_eq!(units("12.34", 2), Ok("1234".into()));
        assert_eq!(units("-12.3400", 2), Ok("-1234".into()));
        assert_eq!(units("5", 3), Ok("5000".into()));
        assert_eq!(units("5000", -3), Ok("5".into()));
        assert_eq!(
            units("99999999999999999999.99", 2),
            Ok("9999999999999999999999".into())
        );
        assert_eq!(units("12.345", 2), Err(ConversionError::Inexact.into()));
        assert_eq!(
            from_minor_units(1234.into(), Scale::new(2)).to_string(),
            "12.34"
        );
    }
}
