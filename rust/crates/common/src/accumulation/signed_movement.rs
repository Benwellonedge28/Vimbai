//! From an opening balance to a closing one.

use super::Measure;
use crate::errors::{CommonError, ValidationError};
use crate::numeric::decimal::{compare_decimal, subtract_decimal, Decimal};
use crate::validation::WorkBudget;

/// A size that is never below nothing, and which way it moves the balance. What raises a balance and what lowers it the caller says:
/// a payment lowers what a customer owes and raises what is in the bank.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Movement<U> {
    Raises(Measure<U>),
    Lowers(Measure<U>),
}

impl<U: Clone + PartialEq> Movement<U> {
    fn signed(&self, budget: &mut WorkBudget) -> Result<Measure<U>, CommonError> {
        let (Movement::Raises(size) | Movement::Lowers(size)) = self;
        if compare_decimal(&size.value, &Decimal::from_integer(0), budget)?.is_lt() {
            // a size with a minus could mean the opposite movement or a mistake
            return Err(ValidationError::OutOfRange.into());
        }
        Ok(match self {
            Movement::Raises(size) => size.clone(),
            Movement::Lowers(size) => Measure::new(size.value.negated(), size.unit.clone()),
        })
    }
}

/// The balance after all the movements.
pub fn closing<U: Clone + PartialEq>(
    opening: &Measure<U>,
    movements: &[Movement<U>],
    budget: &mut WorkBudget,
) -> Result<Measure<U>, CommonError> {
    movements.iter().try_fold(opening.clone(), |balance, next| {
        balance.plus(&next.signed(budget)?, budget)
    })
}

/// How far a stated closing balance is above the one the movements give. Zero means that they agree.
pub fn reconcile<U: Clone + PartialEq>(
    opening: &Measure<U>,
    movements: &[Movement<U>],
    stated: &Measure<U>,
    budget: &mut WorkBudget,
) -> Result<Measure<U>, CommonError> {
    let expected = closing(opening, movements, budget)?;
    // adding nothing checks that the units agree
    let stated = stated.plus(&Measure::zero(expected.unit.clone()), budget)?;
    let difference = subtract_decimal(&stated.value, &expected.value, budget)?;
    Ok(Measure::new(difference, expected.unit))
}

#[cfg(test)]
mod tests {
    use super::super::sum::tests::{budget, usd};
    use super::*;
    use Movement::{Lowers, Raises};

    #[test]
    fn opening_and_movements_give_the_closing_balance() {
        let movements = [
            Raises(usd("1000")),
            Lowers(usd("400.25")),
            Lowers(usd("700")),
        ];
        assert_eq!(
            closing(&usd("50"), &movements, &mut budget()),
            Ok(usd("-50.25"))
        );
        let against = |stated| reconcile(&usd("50"), &movements, &usd(stated), &mut budget());
        assert_eq!(against("-50.25"), Ok(usd("0")));
        // the same size on the other side is not the same balance
        assert_eq!(against("50.25"), Ok(usd("100.50")));
    }

    #[test]
    fn a_minus_in_front_of_a_size_and_another_unit_are_refused() {
        let close = |movement| closing(&usd("0"), &[movement], &mut budget());
        assert_eq!(
            close(Lowers(usd("-5"))),
            Err(ValidationError::OutOfRange.into())
        );
        let euro = Measure::new(usd("5").value, "EUR");
        assert!(close(Raises(euro.clone())).is_err());
        assert!(reconcile(&usd("0"), &[], &euro, &mut budget()).is_err());
    }
}
