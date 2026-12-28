//! A fraction in lowest terms.

use std::cmp::Ordering;

use bigdecimal::num_bigint::BigInt;
use bigdecimal::num_traits::{One, Signed, Zero};

use crate::errors::{ArithmeticError, CommonError};
use crate::numeric::decimal::Decimal;
use crate::numeric::integer::{
    checked_add, checked_divide, checked_multiply, checked_subtract, power_of_ten,
};
use crate::numeric::precision::{coarsest_scale, Coarsest, Scale};
use crate::validation::WorkBudget;

/// An exact fraction. It is always in lowest terms with a denominator above zero, so each value has one form and zero is
/// `0/1`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Rational {
    numerator: BigInt,
    denominator: BigInt,
}

impl Rational {
    pub fn new(
        numerator: BigInt,
        denominator: BigInt,
        budget: &mut WorkBudget,
    ) -> Result<Self, CommonError> {
        if denominator.is_zero() {
            return Err(ArithmeticError::ZeroDenominator.into());
        }
        let divisor = greatest_common_divisor(&numerator, &denominator, budget)?;
        let (numerator, _) = checked_divide(&numerator, &divisor, budget)?;
        let (denominator, _) = checked_divide(&denominator, &divisor, budget)?;
        Ok(if denominator.is_negative() {
            Rational {
                numerator: -numerator,
                denominator: -denominator,
            }
        } else {
            Rational {
                numerator,
                denominator,
            }
        })
    }

    pub fn from_integer(value: BigInt) -> Self {
        Rational {
            numerator: value,
            denominator: BigInt::one(),
        }
    }

    pub fn from_decimal(value: &Decimal, budget: &mut WorkBudget) -> Result<Self, CommonError> {
        let coefficient = value.coefficient();
        if coefficient.is_zero() {
            return Ok(Rational::from_integer(BigInt::zero()));
        }
        let places = value.scale().get();
        let power = power_of_ten(u64::from(places.unsigned_abs()), budget)?;
        if places > 0 {
            Rational::new(coefficient.into_owned(), power, budget)
        } else {
            Ok(Rational::from_integer(checked_multiply(
                &coefficient,
                &power,
                budget,
            )?))
        }
    }

    /// The same value as a decimal. One whose digits never end is refused; rounding it is a separate request.
    pub fn to_decimal(&self, budget: &mut WorkBudget) -> Result<Decimal, CommonError> {
        let places = match coarsest_scale(self, budget)? {
            Coarsest::Any => Scale::WHOLE,
            // a whole number is written out rather than as thousands or millions
            Coarsest::At(scale) => scale.max(Scale::WHOLE),
            Coarsest::Never => return Err(ArithmeticError::Inexact.into()),
        };
        let power = power_of_ten(u64::from(places.get().unsigned_abs()), budget)?;
        let raised = checked_multiply(&self.numerator, &power, budget)?;
        let (coefficient, _) = checked_divide(&raised, &self.denominator, budget)?;
        Ok(Decimal::from_parts(coefficient, places))
    }

    pub fn numerator(&self) -> &BigInt {
        &self.numerator
    }

    /// Always above zero.
    pub fn denominator(&self) -> &BigInt {
        &self.denominator
    }

    pub fn plus(&self, other: &Rational, budget: &mut WorkBudget) -> Result<Self, CommonError> {
        self.joined(other, checked_add, budget)
    }

    pub fn minus(&self, other: &Rational, budget: &mut WorkBudget) -> Result<Self, CommonError> {
        self.joined(other, checked_subtract, budget)
    }

    fn joined(
        &self,
        other: &Rational,
        join: fn(&BigInt, &BigInt, &mut WorkBudget) -> Result<BigInt, CommonError>,
        budget: &mut WorkBudget,
    ) -> Result<Self, CommonError> {
        let left = checked_multiply(&self.numerator, &other.denominator, budget)?;
        let right = checked_multiply(&other.numerator, &self.denominator, budget)?;
        let numerator = join(&left, &right, budget)?;
        let denominator = checked_multiply(&self.denominator, &other.denominator, budget)?;
        Rational::new(numerator, denominator, budget)
    }

    pub fn times(&self, other: &Rational, budget: &mut WorkBudget) -> Result<Self, CommonError> {
        let numerator = checked_multiply(&self.numerator, &other.numerator, budget)?;
        let denominator = checked_multiply(&self.denominator, &other.denominator, budget)?;
        Rational::new(numerator, denominator, budget)
    }

    pub fn over(&self, other: &Rational, budget: &mut WorkBudget) -> Result<Self, CommonError> {
        let numerator = checked_multiply(&self.numerator, &other.denominator, budget)?;
        let denominator = checked_multiply(&self.denominator, &other.numerator, budget)?;
        Rational::new(numerator, denominator, budget)
    }

    pub fn compare(
        &self,
        other: &Rational,
        budget: &mut WorkBudget,
    ) -> Result<Ordering, CommonError> {
        let left = checked_multiply(&self.numerator, &other.denominator, budget)?;
        let right = checked_multiply(&other.numerator, &self.denominator, budget)?;
        Ok(left.cmp(&right))
    }
}

/// Euclid's method. Each round is charged as it comes, so a long one can be stopped.
fn greatest_common_divisor(
    a: &BigInt,
    b: &BigInt,
    budget: &mut WorkBudget,
) -> Result<BigInt, CommonError> {
    let (mut larger, mut smaller) = (a.abs(), b.abs());
    while !smaller.is_zero() {
        let (_, rest) = checked_divide(&larger, &smaller, budget)?;
        larger = std::mem::replace(&mut smaller, rest);
    }
    Ok(larger)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::ResourceError;
    use crate::numeric::decimal::parse_decimal;
    use crate::validation::WorkCost;

    fn plenty() -> WorkBudget {
        WorkBudget::new(WorkCost {
            work: 1_000_000,
            bytes: 1_000_000,
        })
    }

    fn f(numerator: i64, denominator: i64) -> Rational {
        Rational::new(numerator.into(), denominator.into(), &mut plenty()).expect("a fraction")
    }

    #[test]
    fn a_value_has_one_form() {
        assert_eq!(f(2, 6), f(1, 3));
        assert_eq!(f(1, -3), f(-1, 3));
        assert_eq!(f(-4, -8), f(1, 2));
        for denominator in [1, 2, -7] {
            let zero = f(0, denominator);
            assert_eq!(zero, Rational::from_integer(BigInt::zero()));
            assert!(zero.denominator().is_one());
        }
    }

    #[test]
    fn nothing_over_two_is_nothing_and_nothing_over_nothing_is_an_error() {
        assert!(f(0, 2).numerator().is_zero());
        for numerator in [0, 1] {
            assert_eq!(
                Rational::new(numerator.into(), 0.into(), &mut plenty()),
                Err(ArithmeticError::ZeroDenominator.into())
            );
        }
        assert_eq!(
            f(1, 2).over(&f(0, 1), &mut plenty()),
            Err(ArithmeticError::ZeroDenominator.into())
        );
    }

    #[test]
    fn a_third_three_times_is_one() {
        let third = f(1, 3);
        let budget = &mut plenty();
        let two = third.plus(&third, budget).expect("fits");
        assert_eq!(two.plus(&third, budget), Ok(f(1, 1)));
        assert_eq!(two.minus(&third, budget), Ok(third.clone()));
        assert_eq!(third.times(&f(3, 1), budget), Ok(f(1, 1)));
        assert_eq!(f(1, 1).over(&third, budget), Ok(f(3, 1)));
        assert_eq!(third.compare(&f(33, 100), budget), Ok(Ordering::Greater));
        assert_eq!(f(-1, 3).compare(&f(-1, 2), budget), Ok(Ordering::Greater));
    }

    #[test]
    fn a_decimal_survives_becoming_a_fraction_and_back() {
        let budget = &mut plenty();
        for text in ["0.125", "-12.35", "0", "1200", "0.0000001"] {
            let value = parse_decimal(text, budget).expect("a decimal");
            let fraction = Rational::from_decimal(&value, budget).expect("fits");
            assert_eq!(fraction.to_decimal(budget), Ok(value), "{text}");
        }
        assert_eq!(
            f(1, 3).to_decimal(budget),
            Err(ArithmeticError::Inexact.into())
        );
    }

    #[test]
    fn a_fraction_past_the_budget_is_refused() {
        let long: BigInt = "7".repeat(200).parse().expect("digits");
        let mut small = WorkBudget::new(WorkCost {
            work: 20,
            bytes: 10_000,
        });
        assert_eq!(
            Rational::new(long.clone(), long + 1, &mut small),
            Err(ResourceError::WorkExceeded.into())
        );
    }
}
