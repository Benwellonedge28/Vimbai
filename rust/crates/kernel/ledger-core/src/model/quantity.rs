//! A quantity of something with its unit, kept apart from money: seven kilograms and seven dollars are not interchangeable, and
//! quantities in different units do not add.

use vimbai_common::Money;

use crate::foundation::errors::LedgerError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quantity {
    pub amount: Money,
    pub unit: String,
}

impl Quantity {
    pub fn plus(&self, other: &Self) -> Result<Self, LedgerError> {
        if self.unit != other.unit {
            return Err(LedgerError::ScopeMismatch {
                expected: self.unit.clone(),
                found: other.unit.clone(),
            });
        }
        Ok(Self {
            amount: self.amount.plus(&other.amount),
            unit: self.unit.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantities_add_only_in_the_same_unit() {
        let kg = |n: &str| Quantity {
            amount: Money::parse(n).unwrap(),
            unit: "kg".into(),
        };
        assert_eq!(kg("3").plus(&kg("4")).unwrap(), kg("7"));
        let each = Quantity {
            amount: Money::parse("4").unwrap(),
            unit: "each".into(),
        };
        assert!(kg("3").plus(&each).is_err());
    }
}
