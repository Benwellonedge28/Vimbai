//! Turning whole numbers into other forms without changing them.

use bigdecimal::num_bigint::BigInt;
use bigdecimal::num_traits::Zero;

use super::checked::{checked_divide, checked_multiply, power_of_ten};
use crate::errors::{CommonError, ConversionError};
use crate::numeric::decimal::Decimal;
use crate::validation::WorkBudget;

/// The number as an `i64`, or a refusal. It is never cut down to the nearest that fits.
pub fn to_i64(value: &BigInt) -> Result<i64, ConversionError> {
    i64::try_from(value).map_err(|_| ConversionError::Unrepresentable)
}

/// The number as a `u64`. A negative number is refused.
pub fn to_u64(value: &BigInt) -> Result<u64, ConversionError> {
    u64::try_from(value).map_err(|_| ConversionError::Unrepresentable)
}

/// The whole number a decimal stands for. `12.00` is 12; `12.5` is refused.
pub fn exact_integer(value: &Decimal, budget: &mut WorkBudget) -> Result<BigInt, CommonError> {
    let coefficient = value.coefficient();
    let places = value.scale().get();
    if coefficient.is_zero() {
        return Ok(BigInt::zero());
    }
    let power = power_of_ten(u64::from(places.unsigned_abs()), budget)?;
    if places <= 0 {
        return checked_multiply(&coefficient, &power, budget);
    }
    let (whole, rest) = checked_divide(&coefficient, &power, budget)?;
    if rest.is_zero() {
        Ok(whole)
    } else {
        Err(ConversionError::Inexact.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::ResourceError;
    use crate::numeric::decimal::parse_decimal;
    use crate::numeric::precision::Scale;
    use crate::validation::WorkCost;

    fn plenty() -> WorkBudget {
        WorkBudget::new(WorkCost {
            work: 1_000_000,
            bytes: 1_000_000,
        })
    }

    #[test]
    fn a_number_that_does_not_fit_is_refused_not_cut_down() {
        let over = BigInt::from(i64::MAX) + 1;
        assert_eq!(to_i64(&BigInt::from(i64::MAX)), Ok(i64::MAX));
        assert_eq!(to_i64(&over), Err(ConversionError::Unrepresentable));
        assert_eq!(to_u64(&over), Ok(1 << 63));
        assert_eq!(
            to_u64(&BigInt::from(-1)),
            Err(ConversionError::Unrepresentable)
        );
    }

    #[test]
    fn twelve_and_a_half_does_not_become_twelve() {
        let whole = |text: &str| {
            let value = parse_decimal(text, &mut plenty()).expect("a decimal");
            exact_integer(&value, &mut plenty())
        };
        assert_eq!(whole("12.00"), Ok(BigInt::from(12)));
        assert_eq!(whole("-0.000"), Ok(BigInt::from(0)));
        for text in ["12.5", "-12.5", "0.0001"] {
            assert_eq!(whole(text), Err(ConversionError::Inexact.into()), "{text}");
        }
    }

    #[test]
    fn a_scale_below_zero_is_written_out_within_the_budget() {
        let scale = |places: i64| Scale::try_from_i64(places).expect("a scale");
        let thousands = Decimal::from_parts(BigInt::from(12), scale(-3));
        assert_eq!(
            exact_integer(&thousands, &mut plenty()),
            Ok(BigInt::from(12_000))
        );
        let enormous = Decimal::from_parts(BigInt::from(1), scale(-2_000_000_000));
        assert_eq!(
            exact_integer(&enormous, &mut plenty()),
            Err(ResourceError::WorkExceeded.into())
        );
    }
}
