//! When an answer is close enough.

use std::cmp::Ordering;

use bigdecimal::num_bigint::Sign;

use super::Enclosure;
use crate::errors::{CommonError, ValidationError};
use crate::numeric::decimal::{compare_decimal, multiply_decimal, Decimal};
use crate::validation::WorkBudget;

/// How far apart the two ends may be. Meeting either limit is enough. It never makes two different numbers equal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tolerance {
    absolute: Decimal,
    relative: Decimal,
}

impl Tolerance {
    /// `absolute` is in the unit of the answer, and `relative` a part of its size: `0.01` is one per cent. Zero for both accepts only
    /// an exact answer.
    pub fn new(absolute: Decimal, relative: Decimal) -> Result<Self, ValidationError> {
        if absolute.sign() == Sign::Minus || relative.sign() == Sign::Minus {
            return Err(ValidationError::OutOfRange);
        }
        Ok(Tolerance { absolute, relative })
    }

    pub fn accepts(
        &self,
        answer: &Enclosure,
        budget: &mut WorkBudget,
    ) -> Result<bool, CommonError> {
        let width = answer.width(budget)?;
        if compare_decimal(&width, &self.absolute, budget)?.is_le() {
            return Ok(true);
        }
        // the end nearer to zero; when zero may be the answer it has no size to take a part of
        let nearer = match answer.sign() {
            Some(Sign::Plus) => answer.lower().clone(),
            Some(Sign::Minus) => answer.upper().negated(),
            _ => return Ok(false),
        };
        let allowed = multiply_decimal(&nearer, &self.relative, budget)?;
        Ok(compare_decimal(&width, &allowed, budget)? != Ordering::Greater)
    }
}

#[cfg(test)]
mod tests {
    use super::super::error_bounds::tests::{between, budget, d};
    use super::*;

    fn accepts(absolute: &str, relative: &str, answer: Enclosure) -> bool {
        let tolerance = Tolerance::new(d(absolute), d(relative)).expect("not negative");
        tolerance.accepts(&answer, &mut budget()).expect("checked")
    }

    #[test]
    fn no_tolerance_accepts_only_an_exact_answer() {
        assert!(accepts("0", "0", Enclosure::exact(d("5"))));
        assert!(!accepts("0", "0", between("5", "5.000000000000000000001")));
        assert!(Tolerance::new(d("-0.1"), d("0")).is_err());
        assert!(Tolerance::new(d("0"), d("-0.1")).is_err());
    }

    #[test]
    fn a_part_of_the_size_means_nothing_around_zero() {
        assert!(accepts("0", "0.01", between("100", "101")));
        assert!(accepts("0", "0.01", between("-101", "-100")));
        assert!(!accepts("0", "0.01", between("99.9", "101")));
        assert!(!accepts("0", "0.5", between("-0.001", "0.001")));
        assert!(accepts("0.002", "0", between("-0.001", "0.001")));
    }
}
