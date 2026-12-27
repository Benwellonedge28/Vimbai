//! Which of two quantities is more.

use std::cmp::Ordering;

use vimbai_common::validation::WorkBudget;

use crate::quantities::Quantity;
use crate::UnitError;

impl Quantity {
    /// Exact: a kilogram and a thousand grams are equal.
    pub fn compare(&self, other: &Self, budget: &mut WorkBudget) -> Result<Ordering, UnitError> {
        let other = other.convert(self.unit(), budget)?;
        Ok(self.value().compare(other.value(), budget)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{budget, of};

    #[test]
    fn quantities_in_different_units_are_compared_exactly() {
        let compare = |one: Quantity, other: Quantity| one.compare(&other, &mut budget());
        assert_eq!(compare(of("1", "kg"), of("1000", "g")), Ok(Ordering::Equal));
        assert_eq!(
            compare(of("1", "lb"), of("453.592370001", "g")),
            Ok(Ordering::Less)
        );
        assert!(compare(of("1", "kg"), of("1", "m")).is_err());
    }
}
