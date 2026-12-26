//! Adding up values that have a unit.

use crate::errors::{CommonError, ConversionError};
use crate::numeric::decimal::{add_decimal, Decimal};
use crate::primitives::values::Presence;
use crate::validation::WorkBudget;

/// A number and its unit, such as a currency or kilograms. The unit is any type the caller has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Measure<U> {
    pub value: Decimal,
    pub unit: U,
}

impl<U: Clone + PartialEq> Measure<U> {
    pub fn new(value: Decimal, unit: U) -> Self {
        Measure { value, unit }
    }

    pub fn zero(unit: U) -> Self {
        Measure::new(Decimal::from_integer(0), unit)
    }

    pub(super) fn plus(&self, other: &Self, budget: &mut WorkBudget) -> Result<Self, CommonError> {
        if self.unit != other.unit {
            return Err(ConversionError::UnitMismatch.into());
        }
        let value = add_decimal(&self.value, &other.value, budget)?;
        Ok(Measure::new(value, self.unit.clone()))
    }
}

/// The exact total in `unit`. No values at all add up to zero, but one that is absent or null makes the total unknown.
pub fn sum_measures<U: Clone + PartialEq>(
    unit: U,
    values: impl IntoIterator<Item = Presence<Measure<U>>>,
    budget: &mut WorkBudget,
) -> Result<Measure<U>, CommonError> {
    let mut total = Measure::zero(unit);
    for value in values {
        total = total.plus(&value.required()?, budget)?;
    }
    Ok(total)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::errors::ValidationError;
    use crate::numeric::decimal::parse_decimal;
    use crate::validation::WorkCost;

    pub fn budget() -> WorkBudget {
        WorkBudget::new(WorkCost {
            work: 1_000_000,
            bytes: 1_000_000,
        })
    }

    pub fn usd(text: &str) -> Measure<&'static str> {
        let value = parse_decimal(text, &mut budget()).expect("a number");
        Measure::new(value, "USD")
    }

    fn sum(
        values: &[Presence<Measure<&'static str>>],
    ) -> Result<Measure<&'static str>, CommonError> {
        sum_measures("USD", values.to_vec(), &mut budget())
    }

    #[test]
    fn nothing_adds_up_to_zero_but_something_missing_does_not() {
        assert_eq!(sum(&[]), Ok(usd("0")));
        let known = Presence::Present(usd("5"));
        assert_eq!(
            sum(&[known.clone(), Presence::Absent]),
            Err(ValidationError::Missing.into())
        );
        assert_eq!(
            sum(&[known, Presence::Null]),
            Err(ValidationError::Null.into())
        );
    }

    #[test]
    fn a_total_is_exact_and_in_one_unit() {
        let of = |texts: &[&str]| -> Vec<_> {
            texts.iter().map(|t| Presence::Present(usd(t))).collect()
        };
        assert_eq!(sum(&of(&["12", "-5", "3"])), Ok(usd("10")));
        assert_eq!(sum(&of(&["0.1"; 10])), Ok(usd("1")));
        let lot = "9".repeat(40);
        assert_eq!(sum(&of(&[&lot, "0.01"])), Ok(usd(&format!("{lot}.01"))));
        let mut mixed = of(&["12"]);
        let one = Decimal::from_integer(1);
        mixed.push(Presence::Present(Measure::new(one, "EUR")));
        assert_eq!(sum(&mixed), Err(ConversionError::UnitMismatch.into()));
    }
}
