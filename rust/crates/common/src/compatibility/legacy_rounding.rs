//! How older parts rounded, so that their results can be worked out again.

use crate::errors::CommonError;
use crate::numeric::decimal::Decimal;
use crate::numeric::fractions::Rational;
use crate::numeric::precision::Scale;
use crate::numeric::rounding::{quantize, QuantizationPolicy, RoundingMode};
use crate::validation::WorkBudget;

/// The old habit that is being followed. New code names a rounding mode and does not use this.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LegacyRounding {
    /// `Money::round`: halves to the even digit, and never to tens or hundreds: fewer than zero places counts as zero.
    MoneyRound,
    /// `Money::truncate`: the fraction is dropped.
    MoneyTruncate,
}

pub fn legacy_round(
    value: &Decimal,
    places: i32,
    habit: LegacyRounding,
    budget: &mut WorkBudget,
) -> Result<Decimal, CommonError> {
    let (places, mode) = match habit {
        LegacyRounding::MoneyRound => (places.max(0), RoundingMode::HalfEven),
        LegacyRounding::MoneyTruncate => (0, RoundingMode::TowardZero),
    };
    let policy = QuantizationPolicy::to_places(Scale::new(places), mode);
    let value = Rational::from_decimal(value, budget)?;
    Ok(quantize(&value, &policy, budget)?.into_value())
}

#[cfg(test)]
mod tests {
    use super::super::legacy_decimal_text::tests::budget;
    use super::*;
    use crate::Money;

    #[test]
    fn it_agrees_with_the_old_functions() {
        for text in [
            "2.675", "2.665", "-2.675", "0.5", "1.5", "-0.5", "1234.5", "7",
        ] {
            let old = Money::parse(text).expect("an amount");
            let value = Decimal::from_money(&old).expect("a decimal");
            let new = |places, habit| {
                let rounded = legacy_round(&value, places, habit, &mut budget());
                rounded.expect("rounded").into_money()
            };
            for places in [-2, 0, 1, 2, 5] {
                let expected = old.round(places.into());
                assert_eq!(new(places, LegacyRounding::MoneyRound), expected, "{text}");
            }
            assert_eq!(
                new(2, LegacyRounding::MoneyTruncate),
                old.truncate(),
                "{text}"
            );
        }
    }
}
