//! Two decimals with the true answer between them.

use bigdecimal::num_bigint::Sign;

use crate::errors::{ArithmeticError, CommonError, ValidationError};
use crate::numeric::decimal::{compare_decimal, subtract_decimal, Decimal};
use crate::numeric::fractions::Rational;
use crate::numeric::rounding::{quantize, QuantizationPolicy};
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
pub(super) mod tests {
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
    fn ends_the_wrong_way_round_are_refused_and_an_unclear_sign_is_said_to_be() {
        let backwards = Enclosure::new(d("2"), d("1"), Method::Exact, &mut budget());
        assert_eq!(backwards, Err(ValidationError::Conflict.into()));
        assert_eq!(between("-1", "1").sign(), None);
        assert_eq!(between("0", "1").sign(), None);
        assert_eq!(between("1", "2").sign(), Some(Sign::Plus));
        assert_eq!(Enclosure::exact(d("0.0")).sign(), Some(Sign::NoSign));
    }
}
