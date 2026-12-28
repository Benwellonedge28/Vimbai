//! The rate of change of a function of one number.

use bigdecimal::num_bigint::Sign;

use crate::errors::{ArithmeticError, CommonError};
use crate::numeric::approximation::Enclosure;
use crate::numeric::decimal::Decimal;
use crate::numeric::fractions::Rational;
use crate::numeric::precision::PrecisionContext;
use crate::validation::WorkBudget;

/// A number that remembers how it changes with what went in. A function written with these gives its rate of change along
/// with its answer, both exact.
///
/// The number cannot be read inside the function, so the function cannot take another path on one side of a value than on
/// the other. That would make the rate wrong without anyone seeing it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dual {
    value: Rational,
    /// By the first and by the second number that is being moved.
    rates: [Rational; 2],
    /// How the first of the rates changes with the second number.
    both: Rational,
}

fn whole(value: i64) -> Rational {
    Rational::from_integer(value.into())
}

impl Dual {
    /// A number that does not change.
    pub fn constant(value: &Decimal, budget: &mut WorkBudget) -> Result<Self, CommonError> {
        Dual::moving(value, [false, false], budget)
    }

    /// A number that goes in, and whether it is the first, the second, both or neither of those being moved.
    pub(super) fn moving(
        value: &Decimal,
        moves: [bool; 2],
        budget: &mut WorkBudget,
    ) -> Result<Self, CommonError> {
        Ok(Dual {
            value: Rational::from_decimal(value, budget)?,
            rates: moves.map(|moves| whole(moves.into())),
            both: whole(0),
        })
    }

    pub(super) fn rate(&self) -> &Rational {
        &self.rates[0]
    }

    pub(super) fn both(&self) -> &Rational {
        &self.both
    }

    pub fn plus(&self, other: &Dual, budget: &mut WorkBudget) -> Result<Self, CommonError> {
        Ok(Dual {
            value: self.value.plus(&other.value, budget)?,
            rates: [
                self.rates[0].plus(&other.rates[0], budget)?,
                self.rates[1].plus(&other.rates[1], budget)?,
            ],
            both: self.both.plus(&other.both, budget)?,
        })
    }

    pub fn minus(&self, other: &Dual, budget: &mut WorkBudget) -> Result<Self, CommonError> {
        self.plus(&other.scaled(&whole(-1), budget)?, budget)
    }

    pub fn times(&self, other: &Dual, budget: &mut WorkBudget) -> Result<Self, CommonError> {
        let mut rate = |which: usize| {
            let left = self.rates[which].times(&other.value, budget)?;
            left.plus(&self.value.times(&other.rates[which], budget)?, budget)
        };
        let rates = [rate(0)?, rate(1)?];
        let mut both = whole(0);
        for (left, right) in [
            (&self.both, &other.value),
            (&self.rates[0], &other.rates[1]),
            (&self.rates[1], &other.rates[0]),
            (&self.value, &other.both),
        ] {
            both = both.plus(&left.times(right, budget)?, budget)?;
        }
        Ok(Dual {
            value: self.value.times(&other.value, budget)?,
            rates,
            both,
        })
    }

    pub fn over(&self, other: &Dual, budget: &mut WorkBudget) -> Result<Self, CommonError> {
        // 1/v changes by -1/v^2, and that by 2/v^3
        let one_over = whole(1).over(&other.value, budget)?;
        let square = one_over.times(&one_over, budget)?;
        let slope = square.times(&whole(-1), budget)?;
        let bend = square.times(&one_over, budget)?.times(&whole(2), budget)?;
        self.times(&other.through(one_over, &slope, &bend, budget)?, budget)
    }

    /// Multiplied by itself so many times. Below zero it is one over that.
    pub fn to_power(&self, exponent: i32, budget: &mut WorkBudget) -> Result<Self, CommonError> {
        let one = Dual {
            value: whole(1),
            rates: [whole(0), whole(0)],
            both: whole(0),
        };
        let mut result = one.clone();
        let mut base = self.clone();
        let mut left = exponent.unsigned_abs();
        while left > 0 {
            if left & 1 == 1 {
                result = result.times(&base, budget)?;
            }
            left >>= 1;
            if left > 0 {
                base = base.times(&base, budget)?;
            }
        }
        if exponent < 0 {
            return one.over(&result, budget);
        }
        Ok(result)
    }

    /// The size without the sign. At zero it turns a corner and has no rate of change, so there it is refused.
    pub fn abs(&self, budget: &mut WorkBudget) -> Result<Self, CommonError> {
        match self.value.numerator().sign() {
            Sign::Plus => Ok(self.clone()),
            Sign::Minus => self.scaled(&whole(-1), budget),
            Sign::NoSign => Err(ArithmeticError::Undefined.into()),
        }
    }

    fn scaled(&self, by: &Rational, budget: &mut WorkBudget) -> Result<Self, CommonError> {
        Ok(Dual {
            value: self.value.times(by, budget)?,
            rates: [
                self.rates[0].times(by, budget)?,
                self.rates[1].times(by, budget)?,
            ],
            both: self.both.times(by, budget)?,
        })
    }

    /// A function of this number, from its answer, its slope and how the slope changes, all at this value.
    fn through(
        &self,
        value: Rational,
        slope: &Rational,
        bend: &Rational,
        budget: &mut WorkBudget,
    ) -> Result<Self, CommonError> {
        let bent = self.rates[0].times(&self.rates[1], budget)?;
        let bent = bent.times(bend, budget)?;
        Ok(Dual {
            value,
            rates: [
                self.rates[0].times(slope, budget)?,
                self.rates[1].times(slope, budget)?,
            ],
            both: bent.plus(&self.both.times(slope, budget)?, budget)?,
        })
    }
}

/// The rate of change of `function` at `at`, to the number of digits asked for.
pub fn differentiate(
    function: impl Fn(&Dual, &mut WorkBudget) -> Result<Dual, CommonError>,
    at: &Decimal,
    context: &PrecisionContext,
    budget: &mut WorkBudget,
) -> Result<Enclosure, CommonError> {
    let answer = function(&Dual::moving(at, [true, false], budget)?, budget)?;
    Enclosure::of_fraction(answer.rate(), context, budget)
}

#[cfg(test)]
pub(super) mod tests {
    use std::num::NonZeroU32;

    use super::*;
    use crate::errors::ResourceError;
    use crate::numeric::approximation::tests::{budget, d};
    use crate::numeric::rounding::RoundingMode;
    use crate::validation::WorkCost;

    pub fn digits(digits: u32) -> PrecisionContext {
        PrecisionContext {
            digits: NonZeroU32::new(digits).expect("at least one"),
            rounding: RoundingMode::HalfEven,
        }
    }

    #[test]
    fn the_rate_of_a_square_at_three_is_six() {
        let square = |x: &Dual, budget: &mut WorkBudget| x.times(x, budget);
        let rate = differentiate(square, &d("3"), &digits(10), &mut budget());
        assert_eq!(rate, Ok(Enclosure::exact(d("6"))));
    }

    #[test]
    fn a_size_has_no_rate_at_zero() {
        let size = |x: &Dual, budget: &mut WorkBudget| x.abs(budget);
        let at = |x: &str| differentiate(size, &d(x), &digits(5), &mut budget());
        assert_eq!(at("0"), Err(ArithmeticError::Undefined.into()));
        assert_eq!(at("-2"), Ok(Enclosure::exact(d("-1"))));
        assert_eq!(at("0.001"), Ok(Enclosure::exact(d("1"))));
    }

    #[test]
    fn a_value_today_falls_when_the_interest_rises() {
        // 100 / (1 + i)^2 changes by -200 / (1 + i)^3, which at 10% is -150.262960...
        let today = |interest: &Dual, budget: &mut WorkBudget| {
            let growth = Dual::constant(&d("1"), budget)?.plus(interest, budget)?;
            Dual::constant(&d("100"), budget)?.times(&growth.to_power(-2, budget)?, budget)
        };
        let rate = differentiate(today, &d("0.1"), &digits(9), &mut budget()).expect("a rate");
        assert_eq!(rate.lower(), &d("-150.262961"));
        assert_eq!(rate.upper(), &d("-150.262960"));
    }

    #[test]
    fn dividing_by_nothing_and_an_empty_budget_give_no_rate() {
        let one_over =
            |x: &Dual, budget: &mut WorkBudget| Dual::constant(&d("1"), budget)?.over(x, budget);
        let at_zero = differentiate(one_over, &d("0"), &digits(5), &mut budget());
        assert_eq!(at_zero, Err(ArithmeticError::ZeroDenominator.into()));
        let mut nothing = WorkBudget::new(WorkCost::default());
        let refused = differentiate(one_over, &d("2"), &digits(5), &mut nothing);
        assert_eq!(refused, Err(ResourceError::WorkExceeded.into()));
    }
}
