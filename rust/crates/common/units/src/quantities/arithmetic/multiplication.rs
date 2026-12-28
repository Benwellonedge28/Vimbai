//! Multiplying and dividing.

use vimbai_common::numeric::fractions::Rational;
use vimbai_common::validation::WorkBudget;

use crate::quantities::Quantity;
use crate::UnitError;

impl Quantity {
    /// 5 m × 3 m is 15 m².
    pub fn times(&self, other: &Self, budget: &mut WorkBudget) -> Result<Self, UnitError> {
        Ok(Self::new(
            self.value().times(other.value(), budget)?,
            self.unit().with(other.unit(), 1, budget)?,
        ))
    }

    /// 100 km / 2 h is 50 km/h. Dividing by nothing is refused.
    pub fn over(&self, other: &Self, budget: &mut WorkBudget) -> Result<Self, UnitError> {
        Ok(Self::new(
            self.value().over(other.value(), budget)?,
            self.unit().with(other.unit(), -1, budget)?,
        ))
    }

    pub fn scaled(&self, by: &Rational, budget: &mut WorkBudget) -> Result<Self, UnitError> {
        Ok(Self::new(
            self.value().times(by, budget)?,
            self.unit().clone(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::{budget, of};

    #[test]
    fn the_unit_is_multiplied_as_well() {
        let field = of("200", "m").times(&of("50", "m"), &mut budget());
        let field = field.expect("an area");
        assert_eq!(field, of("10000", "m^2"));
        let hectares = field.convert(of("1", "ha").unit(), &mut budget());
        assert_eq!(hectares, Ok(of("1", "ha")));
        let speed = of("100", "km").over(&of("2", "h"), &mut budget());
        assert_eq!(speed, Ok(of("50", "km/h")));
        assert!(of("1", "km").over(&of("0", "h"), &mut budget()).is_err());
        // what cancels is gone
        let share = of("3", "kg")
            .over(&of("4", "kg"), &mut budget())
            .expect("a number");
        assert!(share.unit().terms().next().is_none());
    }
}
