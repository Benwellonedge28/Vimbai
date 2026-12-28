//! What a rounding left out.

use crate::errors::CommonError;
use crate::numeric::decimal::Decimal;
use crate::numeric::fractions::Rational;
use crate::validation::WorkBudget;

/// The original less the rounded value, exactly. It is negative when rounding went up.
pub fn residual(
    original: &Rational,
    rounded: &Decimal,
    budget: &mut WorkBudget,
) -> Result<Rational, CommonError> {
    original.minus(&Rational::from_decimal(rounded, budget)?, budget)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::numeric::decimal::parse_decimal;
    use crate::validation::WorkCost;

    #[test]
    fn a_third_is_rebuilt_from_its_rounded_value_and_what_was_left_out() {
        let budget = &mut WorkBudget::new(WorkCost {
            work: 10_000,
            bytes: 10_000,
        });
        let third = Rational::new(1.into(), 3.into(), budget).expect("a fraction");
        for text in ["0.33", "0.34", "0"] {
            let rounded = parse_decimal(text, budget).expect("a decimal");
            let left = residual(&third, &rounded, budget).expect("within budget");
            let value = Rational::from_decimal(&rounded, budget).expect("within budget");
            assert_eq!(value.plus(&left, budget), Ok(third.clone()));
        }
    }
}
