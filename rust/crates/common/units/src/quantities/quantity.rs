//! An exact figure in one unit.

use vimbai_common::numeric::decimal::parse_decimal;
use vimbai_common::numeric::fractions::Rational;
use vimbai_common::validation::WorkBudget;

use crate::derived::Unit;
use crate::UnitError;

/// The figure may be below zero, or a part of an item. Whoever uses it says whether that makes sense.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quantity {
    value: Rational,
    unit: Unit,
}

impl Quantity {
    pub fn new(value: Rational, unit: Unit) -> Self {
        Self { value, unit }
    }

    /// Reads a figure written as a decimal.
    pub fn parse(figure: &str, unit: Unit, budget: &mut WorkBudget) -> Result<Self, UnitError> {
        let decimal = parse_decimal(figure.trim(), budget)
            .map_err(|_| UnitError::InvalidNumber(figure.to_owned()))?;
        Ok(Self::new(Rational::from_decimal(&decimal, budget)?, unit))
    }

    pub fn value(&self) -> &Rational {
        &self.value
    }

    pub fn unit(&self) -> &Unit {
        &self.unit
    }

    pub fn is_zero(&self) -> bool {
        self.value.numerator() == &0.into()
    }

    pub fn is_negative(&self) -> bool {
        self.value.numerator() < &0.into()
    }

    /// False for half an item.
    pub fn is_whole(&self) -> bool {
        self.value.denominator() == &1.into()
    }
}
