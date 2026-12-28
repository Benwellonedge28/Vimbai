//! Adding, subtracting, multiplying and dividing without losing a digit.

use std::borrow::Cow;

use bigdecimal::num_bigint::BigInt;

use super::Decimal;
use crate::errors::CommonError;
use crate::numeric::fractions::Rational;
use crate::numeric::integer::{checked_add, checked_multiply, checked_subtract, power_of_ten};
use crate::numeric::precision::Scale;
use crate::validation::WorkBudget;

pub fn add_decimal(
    a: &Decimal,
    b: &Decimal,
    budget: &mut WorkBudget,
) -> Result<Decimal, CommonError> {
    if a.is_zero() {
        return Ok(b.clone());
    }
    let (a, b, scale) = lined_up(a, b, budget)?;
    Ok(Decimal::from_parts(checked_add(&a, &b, budget)?, scale))
}

pub fn subtract_decimal(
    a: &Decimal,
    b: &Decimal,
    budget: &mut WorkBudget,
) -> Result<Decimal, CommonError> {
    if a.is_zero() {
        return Ok(b.negated());
    }
    let (a, b, scale) = lined_up(a, b, budget)?;
    Ok(Decimal::from_parts(
        checked_subtract(&a, &b, budget)?,
        scale,
    ))
}

pub fn multiply_decimal(
    a: &Decimal,
    b: &Decimal,
    budget: &mut WorkBudget,
) -> Result<Decimal, CommonError> {
    let scale = a.scale().plus(b.scale())?;
    let product = checked_multiply(&a.coefficient(), &b.coefficient(), budget)?;
    Ok(Decimal::from_parts(product, scale))
}

/// Divide exactly. The answer is a fraction, because the digits of most divisions never end. Turn it into a decimal with
/// [`Rational::to_decimal`] when they do end, or round it with [`quantize`](crate::numeric::rounding::quantize).
pub fn divide_decimal(
    a: &Decimal,
    b: &Decimal,
    budget: &mut WorkBudget,
) -> Result<Rational, CommonError> {
    let a = Rational::from_decimal(a, budget)?;
    let b = Rational::from_decimal(b, budget)?;
    a.over(&b, budget)
}

/// Both coefficients at the finer of the two scales. A zero has nothing to line up, however far away its scale is.
fn lined_up<'a>(
    a: &'a Decimal,
    b: &'a Decimal,
    budget: &mut WorkBudget,
) -> Result<(Cow<'a, BigInt>, Cow<'a, BigInt>, Scale), CommonError> {
    let (x, y) = (a.coefficient(), b.coefficient());
    if b.is_zero() || a.scale() == b.scale() {
        return Ok((x, y, a.scale()));
    }
    let power = power_of_ten(a.scale().distance(b.scale()), budget)?;
    if a.scale() < b.scale() {
        let raised = checked_multiply(&x, &power, budget)?;
        Ok((Cow::Owned(raised), y, b.scale()))
    } else {
        let raised = checked_multiply(&y, &power, budget)?;
        Ok((x, Cow::Owned(raised), a.scale()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::{ArithmeticError, ResourceError};
    use crate::numeric::decimal::parse_decimal;
    use crate::validation::WorkCost;

    fn plenty() -> WorkBudget {
        WorkBudget::new(WorkCost {
            work: 1_000_000,
            bytes: 1_000_000,
        })
    }

    fn d(text: &str) -> Decimal {
        parse_decimal(text, &mut plenty()).expect("a decimal")
    }

    #[test]
    fn a_tenth_and_two_tenths_are_three_tenths() {
        assert_eq!(
            add_decimal(&d("0.1"), &d("0.2"), &mut plenty()),
            Ok(d("0.3"))
        );
        assert_eq!(
            subtract_decimal(&d("0.3"), &d("0.1"), &mut plenty()),
            Ok(d("0.2"))
        );
        assert_eq!(
            multiply_decimal(&d("-1.5"), &d("0.05"), &mut plenty()),
            Ok(d("-0.075"))
        );
    }

    #[test]
    fn adding_a_little_to_a_lot_keeps_both() {
        let lot = d(&"9".repeat(60));
        let little = d("0.0000001");
        let sum = add_decimal(&lot, &little, &mut plenty()).expect("fits");
        assert_eq!(subtract_decimal(&sum, &lot, &mut plenty()), Ok(little));
    }

    #[test]
    fn a_third_stays_a_third() {
        let third = divide_decimal(&d("1"), &d("3"), &mut plenty()).expect("a fraction");
        assert_eq!(
            third.to_decimal(&mut plenty()),
            Err(ArithmeticError::Inexact.into())
        );
        assert_eq!(
            third.times(&Rational::from_integer(3.into()), &mut plenty()),
            Ok(Rational::from_integer(1.into()))
        );
        let eighth = divide_decimal(&d("1"), &d("8"), &mut plenty()).expect("a fraction");
        assert_eq!(eighth.to_decimal(&mut plenty()), Ok(d("0.125")));
        for part in ["1", "0"] {
            assert_eq!(
                divide_decimal(&d(part), &d("0.00"), &mut plenty()),
                Err(ArithmeticError::ZeroDenominator.into())
            );
        }
    }

    #[test]
    fn a_far_away_scale_is_refused_before_its_zeros_are_written() {
        let tiny = Decimal::from_parts(1.into(), Scale::new(2_000_000_000));
        let one = d("1");
        for (a, b) in [(&tiny, &one), (&one, &tiny)] {
            let mut budget = plenty();
            assert_eq!(
                add_decimal(a, b, &mut budget),
                Err(ResourceError::WorkExceeded.into())
            );
            assert_eq!(budget.bytes_peak(), 0);
        }
        assert_eq!(
            multiply_decimal(&tiny, &tiny, &mut plenty()),
            Err(ArithmeticError::Overflow.into())
        );
    }

    #[test]
    fn a_zero_costs_nothing_to_line_up() {
        let zero = Decimal::from_parts(0.into(), Scale::new(2_000_000_000));
        let one = d("1");
        assert_eq!(
            add_decimal(&zero, &one, &mut plenty()),
            Ok(Decimal::from_integer(1))
        );
        assert_eq!(
            add_decimal(&one, &zero, &mut plenty()),
            Ok(Decimal::from_integer(1))
        );
        assert_eq!(
            subtract_decimal(&zero, &one, &mut plenty()),
            Ok(Decimal::from_integer(-1))
        );
    }
}
