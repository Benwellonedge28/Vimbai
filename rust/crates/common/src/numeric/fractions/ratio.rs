//! How many times one quantity goes into another.

use super::Rational;
use crate::errors::CommonError;
use crate::numeric::decimal::Decimal;
use crate::validation::WorkBudget;

/// One quantity over another of the same unit, kept exact. It has no unit of its own.
///
/// This type cannot tell dollars from hours. Whoever knows the units checks them before making one.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Ratio(Rational);

impl Ratio {
    pub fn new(value: Rational) -> Self {
        Ratio(value)
    }

    /// `part` over `whole`. A whole of zero is refused: nothing over nothing is not zero.
    pub fn of(
        part: &Decimal,
        whole: &Decimal,
        budget: &mut WorkBudget,
    ) -> Result<Self, CommonError> {
        let part = Rational::from_decimal(part, budget)?;
        let whole = Rational::from_decimal(whole, budget)?;
        Ok(Ratio(part.over(&whole, budget)?))
    }

    pub fn value(&self) -> &Rational {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::ArithmeticError;
    use crate::numeric::decimal::parse_decimal;
    use crate::validation::WorkCost;

    #[test]
    fn a_ratio_stays_a_fraction_and_needs_a_whole() {
        let budget = &mut WorkBudget::new(WorkCost {
            work: 10_000,
            bytes: 10_000,
        });
        let mut d = |text: &str| parse_decimal(text, budget).expect("a decimal");
        let (half, one_and_a_half, zero) = (d("0.5"), d("1.50"), d("0"));
        let third = Rational::new(1.into(), 3.into(), budget).expect("a fraction");
        assert_eq!(
            Ratio::of(&half, &one_and_a_half, budget),
            Ok(Ratio::new(third))
        );
        for part in [&zero, &half] {
            assert_eq!(
                Ratio::of(part, &zero, budget),
                Err(ArithmeticError::ZeroDenominator.into())
            );
        }
    }
}
