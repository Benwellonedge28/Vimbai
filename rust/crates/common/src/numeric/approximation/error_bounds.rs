//! Two decimals with the true answer between them.

use bigdecimal::num_bigint::Sign;

use crate::errors::{ArithmeticError, CommonError, ValidationError};
use crate::numeric::decimal::{
    add_decimal, compare_decimal, multiply_decimal, subtract_decimal, Decimal,
};
use crate::numeric::fractions::Rational;
use crate::numeric::precision::PrecisionContext;
use crate::numeric::rounding::{quantize, round_to_digits, QuantizationPolicy, RoundingMode};
use crate::validation::WorkBudget;

/// How the ends were found. A method that starts to give other digits gets a new name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Method {
    /// Nothing was approximated.
    Exact,
    ExponentialSeries1,
    LogarithmSeries1,
    IntegerRoot1,
    Bisection1,
    /// A fraction, cut off below and above.
    RoundedOutward1,
    /// Every answer for a whole range of what goes in.
    Interval1,
    /// The bell curve, from a sum of terms that only add up.
    NormalSeries1,
}

/// The true answer is at one of the ends or between them. That is proven, not estimated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Enclosure {
    lower: Decimal,
    upper: Decimal,
    method: Method,
}

impl Enclosure {
    pub fn new(
        lower: Decimal,
        upper: Decimal,
        method: Method,
        budget: &mut WorkBudget,
    ) -> Result<Self, CommonError> {
        if compare_decimal(&lower, &upper, budget)?.is_gt() {
            return Err(ValidationError::Conflict.into());
        }
        Ok(Enclosure {
            lower,
            upper,
            method,
        })
    }

    pub fn exact(value: Decimal) -> Self {
        Enclosure {
            lower: value.clone(),
            upper: value,
            method: Method::Exact,
        }
    }

    /// A fraction between two decimals of that many digits, or exactly when it fits in them. The rounding named in the context
    /// is not used: the ends always go outward.
    pub fn of_fraction(
        value: &Rational,
        context: &PrecisionContext,
        budget: &mut WorkBudget,
    ) -> Result<Self, CommonError> {
        let mut toward = |rounding| -> Result<Decimal, CommonError> {
            let context = PrecisionContext {
                rounding,
                ..*context
            };
            Ok(round_to_digits(value, &context, budget)?.into_value())
        };
        let lower = toward(RoundingMode::TowardNegative)?;
        let upper = toward(RoundingMode::TowardPositive)?;
        if lower == upper {
            return Ok(Enclosure::exact(lower));
        }
        Enclosure::new(lower, upper, Method::RoundedOutward1, budget)
    }

    /// Every sum of a number in this one and a number in the other. So with the next three.
    pub fn plus(&self, other: &Self, budget: &mut WorkBudget) -> Result<Self, CommonError> {
        let lower = add_decimal(&self.lower, &other.lower, budget)?;
        let upper = add_decimal(&self.upper, &other.upper, budget)?;
        Enclosure::new(lower, upper, Method::Interval1, budget)
    }

    pub fn minus(&self, other: &Self, budget: &mut WorkBudget) -> Result<Self, CommonError> {
        self.plus(&other.negated(), budget)
    }

    pub fn times(&self, other: &Self, budget: &mut WorkBudget) -> Result<Self, CommonError> {
        let mut lower = multiply_decimal(&self.lower, &other.lower, budget)?;
        let mut upper = lower.clone();
        for (a, b) in [
            (&self.lower, &other.upper),
            (&self.upper, &other.lower),
            (&self.upper, &other.upper),
        ] {
            let product = multiply_decimal(a, b, budget)?;
            if compare_decimal(&product, &lower, budget)?.is_lt() {
                lower = product;
            } else if compare_decimal(&product, &upper, budget)?.is_gt() {
                upper = product;
            }
        }
        Enclosure::new(lower, upper, Method::Interval1, budget)
    }

    /// A number times itself is never below zero. `times` cannot know that both are the same number, and gives a wider answer.
    pub fn squared(&self, budget: &mut WorkBudget) -> Result<Self, CommonError> {
        let zero = Decimal::from_integer(0);
        let product = self.times(self, budget)?;
        if product.lower.sign() == Sign::Minus {
            return Enclosure::new(zero, product.upper, Method::Interval1, budget);
        }
        Ok(product)
    }

    pub fn negated(&self) -> Self {
        Enclosure {
            lower: self.upper.negated(),
            upper: self.lower.negated(),
            method: self.method,
        }
    }

    pub fn lower(&self) -> &Decimal {
        &self.lower
    }

    pub fn upper(&self) -> &Decimal {
        &self.upper
    }

    pub fn method(&self) -> Method {
        self.method
    }

    pub fn width(&self, budget: &mut WorkBudget) -> Result<Decimal, CommonError> {
        subtract_decimal(&self.upper, &self.lower, budget)
    }

    pub fn contains(&self, value: &Decimal, budget: &mut WorkBudget) -> Result<bool, CommonError> {
        Ok(compare_decimal(&self.lower, value, budget)?.is_le()
            && compare_decimal(value, &self.upper, budget)?.is_le())
    }

    /// The sign of the true answer, or `None` when zero is among the possible answers and not the only one.
    pub fn sign(&self) -> Option<Sign> {
        (self.lower.sign() == self.upper.sign()).then(|| self.lower.sign())
    }

    /// The true answer rounded as asked. When the two ends would round to different values it is not known which is right, and it has
    /// to be worked out more finely first.
    pub fn rounded(
        &self,
        policy: &QuantizationPolicy,
        budget: &mut WorkBudget,
    ) -> Result<Decimal, CommonError> {
        let mut round = |end: &Decimal| -> Result<Decimal, CommonError> {
            let end = Rational::from_decimal(end, budget)?;
            Ok(quantize(&end, policy, budget)?.into_value())
        };
        let (lower, upper) = (round(&self.lower)?, round(&self.upper)?);
        if lower == upper {
            Ok(lower)
        } else {
            Err(ArithmeticError::NotConverged.into())
        }
    }
}

#[cfg(test)]
pub(in crate::numeric) mod tests {
    use super::*;
    use crate::numeric::decimal::parse_decimal;
    use crate::numeric::precision::Scale;
    use crate::numeric::rounding::RoundingMode;
    use crate::validation::WorkCost;

    pub fn budget() -> WorkBudget {
        WorkBudget::new(WorkCost {
            work: 50_000_000,
            bytes: 10_000_000,
        })
    }

    pub fn d(text: &str) -> Decimal {
        parse_decimal(text, &mut budget()).expect("a number")
    }

    pub fn between(lower: &str, upper: &str) -> Enclosure {
        Enclosure::new(d(lower), d(upper), Method::Bisection1, &mut budget()).expect("in order")
    }

    #[test]
    fn it_is_rounded_only_when_both_ends_agree() {
        let cents = QuantizationPolicy::to_places(Scale::new(2), RoundingMode::HalfUp);
        let rounded = |enclosure: Enclosure| enclosure.rounded(&cents, &mut budget());
        assert_eq!(
            rounded(between("1.2349", "1.2351")),
            Err(ArithmeticError::NotConverged.into())
        );
        assert_eq!(rounded(between("1.2351", "1.2399")), Ok(d("1.24")));
        assert_eq!(rounded(Enclosure::exact(d("1.235"))), Ok(d("1.24")));
    }

    #[test]
    fn a_range_holds_every_answer() {
        let ends = |e: Result<Enclosure, CommonError>| {
            let e = e.expect("a range");
            (e.lower().clone(), e.upper().clone())
        };
        let (a, b) = (between("-2", "3"), between("-5", "0.5"));
        assert_eq!(ends(a.plus(&b, &mut budget())), (d("-7"), d("3.5")));
        assert_eq!(ends(a.minus(&b, &mut budget())), (d("-2.5"), d("8")));
        assert_eq!(ends(a.times(&b, &mut budget())), (d("-15"), d("10")));
        assert_eq!(ends(a.times(&a, &mut budget())), (d("-6"), d("9")));
        assert_eq!(ends(a.squared(&mut budget())), (d("0"), d("9")));
        let below = between("-3", "-2");
        assert_eq!(ends(below.squared(&mut budget())), (d("4"), d("9")));
    }

    #[test]
    fn a_fraction_is_exact_when_it_fits_and_goes_outward_when_not() {
        let context = PrecisionContext {
            digits: std::num::NonZeroU32::new(3).expect("three"),
            rounding: RoundingMode::HalfEven,
        };
        let of = |numerator: i64, denominator: i64| {
            let value = Rational::new(numerator.into(), denominator.into(), &mut budget());
            Enclosure::of_fraction(&value.expect("a fraction"), &context, &mut budget())
        };
        assert_eq!(of(1, 8), Ok(Enclosure::exact(d("0.125"))));
        let third = of(-1, 3).expect("two ends");
        assert_eq!((third.lower(), third.upper()), (&d("-0.334"), &d("-0.333")));
        assert_eq!(third.method(), Method::RoundedOutward1);
    }

    #[test]
    fn ends_the_wrong_way_round_are_refused_and_an_unclear_sign_is_said_to_be() {
        let backwards = Enclosure::new(d("2"), d("1"), Method::Exact, &mut budget());
        assert_eq!(backwards, Err(ValidationError::Conflict.into()));
        assert_eq!(between("-1", "1").sign(), None);
        assert_eq!(between("0", "1").sign(), None);
        assert_eq!(between("1", "2").sign(), Some(Sign::Plus));
        assert_eq!(Enclosure::exact(d("0.0")).sign(), Some(Sign::NoSign));
    }
}
