//! What a decimal is made of.

use std::borrow::Cow;

use bigdecimal::num_bigint::{BigInt, Sign};
use bigdecimal::BigDecimal;

use crate::errors::ArithmeticError;
use crate::numeric::precision::Scale;
use crate::Money;

/// A whole number and the place of its decimal point: `coefficient / 10^scale`.
///
/// It is the number inside a [`Money`], without being an amount of anything. The places it was written with are kept, but two
/// decimals are equal when their values are: `1.5` equals `1.50`.
#[derive(Clone, Debug)]
pub struct Decimal(BigDecimal);

impl Decimal {
    pub fn from_parts(coefficient: BigInt, scale: Scale) -> Self {
        Decimal(BigDecimal::new(coefficient, i64::from(scale.get())))
    }

    pub fn from_integer(value: impl Into<BigInt>) -> Self {
        Decimal::from_parts(value.into(), Scale::WHOLE)
    }

    /// The number in an amount. Only an amount with more than two thousand million places is refused.
    pub fn from_money(amount: &Money) -> Result<Self, ArithmeticError> {
        let value = amount.as_decimal();
        Scale::try_from_i64(value.fractional_digit_count())?;
        Ok(Decimal(value.clone()))
    }

    /// Read this number as an amount. Saying so is the caller's decision, so it is never done silently.
    pub fn into_money(self) -> Money {
        Money::from_decimal(self.0)
    }

    pub fn coefficient(&self) -> Cow<'_, BigInt> {
        self.0.as_bigint_and_scale().0
    }

    pub fn scale(&self) -> Scale {
        // every way of making a `Decimal` checks this first
        Scale::try_from_i64(self.0.fractional_digit_count()).unwrap_or_default()
    }

    pub fn sign(&self) -> Sign {
        self.0.sign()
    }

    pub fn is_zero(&self) -> bool {
        self.sign() == Sign::NoSign
    }

    pub fn negated(&self) -> Self {
        Decimal(-self.0.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_value_at_another_scale_is_equal_and_keeps_its_places() {
        let short = Decimal::from_parts(15.into(), Scale::new(1));
        let long = Decimal::from_parts(1_500.into(), Scale::new(3));
        assert_eq!(short, long);
        assert_eq!(
            (short.scale(), long.scale()),
            (Scale::new(1), Scale::new(3))
        );
    }

    #[test]
    fn an_amount_goes_in_and_comes_out_unchanged_however_long() {
        for text in ["12.50", "-0.0000001", &"9".repeat(500)] {
            let amount = Money::parse(text).expect("an amount");
            let number = Decimal::from_money(&amount).expect("a scale");
            assert_eq!(number.into_money().to_string(), amount.to_string());
        }
    }
}
