//! How many decimal places an amount has, and whether it fits in fewer.

use crate::errors::{ArithmeticError, CommonError};
use crate::numeric::decimal::Decimal;
use crate::numeric::fractions::Rational;
use crate::numeric::precision::{is_representable, Scale};
use crate::validation::WorkBudget;
use crate::Money;

/// The places it was given with: two for 1.50. This is how it was written and says nothing about its value.
pub fn written_places(amount: &Money) -> Result<Scale, ArithmeticError> {
    Ok(Decimal::from_money(amount)?.scale())
}

/// Whether the value can be written with that many places and lose nothing. 1.50 fits in one place and 1.55 does not.
pub fn fits_places(
    amount: &Money,
    places: Scale,
    budget: &mut WorkBudget,
) -> Result<bool, CommonError> {
    let value = Rational::from_decimal(&Decimal::from_money(amount)?, budget)?;
    is_representable(&value, places, budget)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validation::WorkCost;

    #[test]
    fn places_written_and_places_needed_are_two_different_things() {
        let amount = Money::parse("1.50").expect("an amount");
        let budget = &mut WorkBudget::new(WorkCost {
            work: 10_000,
            bytes: 10_000,
        });
        assert_eq!(written_places(&amount), Ok(Scale::new(2)));
        assert_eq!(fits_places(&amount, Scale::new(1), budget), Ok(true));
        assert_eq!(fits_places(&amount, Scale::WHOLE, budget), Ok(false));
    }
}
