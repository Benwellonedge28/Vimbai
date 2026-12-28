//! Rounding to a step, such as one cent or five cents.

use bigdecimal::num_bigint::{BigInt, Sign};
use bigdecimal::num_traits::{One, Signed, Zero};

use super::{residual, RoundingMode};
use crate::errors::{ArithmeticError, CommonError};
use crate::numeric::decimal::Decimal;
use crate::numeric::fractions::Rational;
use crate::numeric::integer::{checked_divide, checked_multiply, power_of_ten};
use crate::numeric::precision::{Exactness, PrecisionContext, Scale};
use crate::validation::WorkBudget;

/// The step to round to, and how.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuantizationPolicy {
    step: Decimal,
    mode: RoundingMode,
}

impl QuantizationPolicy {
    /// Round to multiples of `step`, which must be more than zero. A step of 0.05 gives prices that end in 0 or 5 cents.
    pub fn to_step(step: Decimal, mode: RoundingMode) -> Result<Self, ArithmeticError> {
        if step.sign() == Sign::Plus {
            Ok(QuantizationPolicy { step, mode })
        } else {
            Err(ArithmeticError::Undefined)
        }
    }

    /// Round to a number of decimal places.
    pub fn to_places(places: Scale, mode: RoundingMode) -> Self {
        QuantizationPolicy {
            step: Decimal::from_parts(BigInt::one(), places),
            mode,
        }
    }

    pub fn step(&self) -> &Decimal {
        &self.step
    }

    pub fn mode(&self) -> RoundingMode {
        self.mode
    }
}

/// A rounded value and exactly what the rounding left out: `value + residual` is the original.
///
/// Who receives or bears the residual is for the caller to decide.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quantized {
    value: Decimal,
    residual: Rational,
}

impl Quantized {
    pub fn value(&self) -> &Decimal {
        &self.value
    }

    pub fn residual(&self) -> &Rational {
        &self.residual
    }

    pub fn exactness(&self) -> Exactness {
        if self.residual.numerator().is_zero() {
            Exactness::Exact
        } else {
            Exactness::Rounded
        }
    }

    pub fn into_value(self) -> Decimal {
        self.value
    }
}

/// Round to the step the policy names. The answer has as many decimal places as the step.
pub fn quantize(
    value: &Rational,
    policy: &QuantizationPolicy,
    budget: &mut WorkBudget,
) -> Result<Quantized, CommonError> {
    // value / step, with the step written as coefficient / 10^places
    let places = policy.step.scale();
    let power = power_of_ten(u64::from(places.get().unsigned_abs()), budget)?;
    let step = policy.step.coefficient();
    let (over, under) = if places.get() >= 0 {
        (power, step.into_owned())
    } else {
        (BigInt::one(), checked_multiply(&step, &power, budget)?)
    };
    let numerator = checked_multiply(value.numerator(), &over, budget)?;
    let denominator = checked_multiply(value.denominator(), &under, budget)?;
    let steps = round_quotient(&numerator, &denominator, policy.mode, budget)?;
    let rounded = Decimal::from_parts(
        checked_multiply(&steps, &policy.step.coefficient(), budget)?,
        places,
    );
    let residual = residual(value, &rounded, budget)?;
    Ok(Quantized {
        value: rounded,
        residual,
    })
}

/// Round to a number of significant digits.
pub fn round_to_digits(
    value: &Rational,
    context: &PrecisionContext,
    budget: &mut WorkBudget,
) -> Result<Quantized, CommonError> {
    let digits = i64::from(context.digits.get());
    if value.numerator().is_zero() {
        return quantize(
            value,
            &QuantizationPolicy::to_places(Scale::WHOLE, context.rounding),
            budget,
        );
    }
    // the size of the value in powers of ten, from its length in bits, is right or one or two too high
    let bits = |number: &BigInt| i128::from(number.bits());
    let tens = (bits(value.numerator()) - bits(value.denominator()) + 1) * 30_103 / 100_000 + 1;
    let guess = i64::try_from(i128::from(digits) - tens).map_err(|_| ArithmeticError::Overflow)?;
    let wanted = power_of_ten(u64::from(context.digits.get()) - 1, budget)?;
    let mut places = Scale::try_from_i64(guess)?;
    loop {
        let policy = QuantizationPolicy::to_places(places, RoundingMode::TowardZero);
        let cut = quantize(value, &policy, budget)?.into_value();
        if cut.coefficient().abs() >= wanted {
            let policy = QuantizationPolicy::to_places(places, context.rounding);
            return quantize(value, &policy, budget);
        }
        places = places.plus(Scale::new(1))?;
    }
}

/// `numerator / denominator` to a whole number. The denominator is above zero.
fn round_quotient(
    numerator: &BigInt,
    denominator: &BigInt,
    mode: RoundingMode,
    budget: &mut WorkBudget,
) -> Result<BigInt, CommonError> {
    let (nearer, rest) = checked_divide(numerator, denominator, budget)?;
    if rest.is_zero() {
        return Ok(nearer);
    }
    let negative = numerator.is_negative();
    let half = (rest.abs() * 2_u8).cmp(denominator);
    if mode.steps_away(negative, nearer.bit(0), half) {
        let step = if negative { -1 } else { 1 };
        Ok(nearer + step)
    } else {
        Ok(nearer)
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

    use super::*;
    use crate::errors::ResourceError;
    use crate::numeric::decimal::parse_decimal;
    use crate::validation::WorkCost;

    fn plenty() -> WorkBudget {
        WorkBudget::new(WorkCost {
            work: 10_000_000,
            bytes: 10_000_000,
        })
    }

    fn d(text: &str) -> Decimal {
        parse_decimal(text, &mut plenty()).expect("a decimal")
    }

    fn r(text: &str) -> Rational {
        Rational::from_decimal(&d(text), &mut plenty()).expect("a fraction")
    }

    fn fraction(numerator: i64, denominator: i64) -> Rational {
        Rational::new(numerator.into(), denominator.into(), &mut plenty()).expect("a fraction")
    }

    fn to_step(value: &Rational, step: &str, mode: RoundingMode) -> Quantized {
        let policy = QuantizationPolicy::to_step(d(step), mode).expect("a step");
        quantize(value, &policy, &mut plenty()).expect("within budget")
    }

    #[test]
    fn each_mode_treats_ties_and_signs_as_its_name_says() {
        use RoundingMode::*;
        // worked out by hand, for -2.5, -1.5, -1.4, -0.6, 0.6, 1.4, 1.5 and 2.5
        let values = ["-2.5", "-1.5", "-1.4", "-0.6", "0.6", "1.4", "1.5", "2.5"];
        for (mode, expected) in [
            (HalfEven, [-2, -2, -1, -1, 1, 1, 2, 2]),
            (HalfUp, [-3, -2, -1, -1, 1, 1, 2, 3]),
            (HalfDown, [-2, -1, -1, -1, 1, 1, 1, 2]),
            (TowardZero, [-2, -1, -1, 0, 0, 1, 1, 2]),
            (AwayFromZero, [-3, -2, -2, -1, 1, 2, 2, 3]),
            (TowardPositive, [-2, -1, -1, 0, 1, 2, 2, 3]),
            (TowardNegative, [-3, -2, -2, -1, 0, 1, 1, 2]),
        ] {
            for (value, expected) in values.iter().zip(expected) {
                let rounded = to_step(&r(value), "1", mode);
                assert_eq!(
                    rounded.value(),
                    &Decimal::from_parts(BigInt::from(expected), Scale::WHOLE),
                    "{value} {mode:?}"
                );
            }
        }
    }

    #[test]
    fn the_rounded_value_and_what_is_left_make_the_original() {
        let halved = to_step(&r("-2.5"), "1", RoundingMode::HalfEven);
        assert_eq!((halved.value(), halved.residual()), (&d("-2"), &r("-0.5")));
        let halved = to_step(&r("-2.5"), "1", RoundingMode::HalfUp);
        assert_eq!((halved.value(), halved.residual()), (&d("-3"), &r("0.5")));

        let third = to_step(&fraction(1, 3), "0.01", RoundingMode::HalfEven);
        assert_eq!(third.value(), &d("0.33"));
        assert_eq!(third.residual(), &fraction(1, 300));
        assert_eq!(third.exactness(), Exactness::Rounded);

        for mode in RoundingMode::ALL {
            for numerator in -20..=20 {
                let original = fraction(numerator, 7);
                let rounded = to_step(&original, "0.05", mode);
                let value = Rational::from_decimal(rounded.value(), &mut plenty()).expect("fits");
                assert_eq!(
                    value.plus(rounded.residual(), &mut plenty()),
                    Ok(original),
                    "{numerator}/7 {mode:?}"
                );
            }
        }
    }

    #[test]
    fn a_value_already_on_the_step_is_left_exact_by_every_mode() {
        for mode in RoundingMode::ALL {
            let kept = to_step(&r("-12.35"), "0.05", mode);
            assert_eq!(kept.exactness(), Exactness::Exact);
            assert_eq!(kept.value(), &d("-12.35"));
        }
    }

    #[test]
    fn steps_need_not_be_powers_of_ten() {
        let price = r("12.37");
        assert_eq!(
            to_step(&price, "0.05", RoundingMode::HalfEven).value(),
            &d("12.35")
        );
        assert_eq!(
            to_step(&price, "5", RoundingMode::AwayFromZero).value(),
            &d("15")
        );
        let thousands = QuantizationPolicy::to_places(Scale::new(-3), RoundingMode::HalfEven);
        let rounded = quantize(&r("12500.01"), &thousands, &mut plenty()).expect("fits");
        assert_eq!(rounded.value(), &d("13000"));
    }

    #[test]
    fn a_step_of_nothing_or_less_is_refused() {
        for step in ["0", "0.00", "-0.01"] {
            assert_eq!(
                QuantizationPolicy::to_step(d(step), RoundingMode::HalfEven),
                Err(ArithmeticError::Undefined)
            );
        }
    }

    #[test]
    fn two_long_values_that_differ_in_the_last_digit_stay_different() {
        let long = "9".repeat(80);
        let (low, high) = (r(&format!("{long}.4")), r(&format!("{long}.6")));
        let round = |value| to_step(value, "1", RoundingMode::HalfEven).into_value();
        assert_eq!(round(&low), d(&long));
        assert_eq!(round(&high), d(&format!("1{}", "0".repeat(80))));
    }

    #[test]
    fn significant_digits_are_counted_from_the_first_that_is_not_zero() {
        let context = |digits| PrecisionContext {
            digits: NonZeroU32::new(digits).expect("not zero"),
            rounding: RoundingMode::HalfEven,
        };
        for (value, digits, expected) in [
            (r("0.00123456"), 4, "0.001235"),
            (r("123456"), 2, "120000"),
            (r("-999.6"), 3, "-1000"),
            (r("999.4"), 3, "999"),
            (r("1000"), 1, "1000"),
            (r("0"), 5, "0"),
            (fraction(2, 3), 5, "0.66667"),
            (fraction(200, 3), 5, "66.667"),
            (fraction(1, 1024), 3, "0.000977"),
        ] {
            let rounded = round_to_digits(&value, &context(digits), &mut plenty()).expect("fits");
            assert_eq!(rounded.value(), &d(expected));
        }
    }

    #[test]
    fn an_impossible_number_of_places_is_refused_before_it_is_built() {
        let policy =
            QuantizationPolicy::to_places(Scale::new(2_000_000_000), RoundingMode::HalfEven);
        assert_eq!(
            quantize(&fraction(1, 3), &policy, &mut plenty()),
            Err(ResourceError::WorkExceeded.into())
        );
    }
}
