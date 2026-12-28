//! Adding and taking away.

use vimbai_common::numeric::fractions::Rational;
use vimbai_common::validation::WorkBudget;

use crate::derived::Unit;
use crate::quantities::Quantity;
use crate::UnitError;

impl Quantity {
    /// The answer is in the unit of the first. Degrees on a scale that does not begin at nothing cannot be added.
    pub fn plus(&self, other: &Self, budget: &mut WorkBudget) -> Result<Self, UnitError> {
        self.joined(other, Rational::plus, budget)
    }

    pub fn minus(&self, other: &Self, budget: &mut WorkBudget) -> Result<Self, UnitError> {
        self.joined(other, Rational::minus, budget)
    }

    fn joined<E>(
        &self,
        other: &Self,
        join: fn(&Rational, &Rational, &mut WorkBudget) -> Result<Rational, E>,
        budget: &mut WorkBudget,
    ) -> Result<Self, UnitError>
    where
        UnitError: From<E>,
    {
        if self.unit().alone().is_some_and(|unit| unit.zero.is_some()) {
            return Err(UnitError::ReadingOrDifference(self.unit().to_string()));
        }
        let other = other.convert(self.unit(), budget)?;
        let value = join(self.value(), other.value(), budget)?;
        Ok(Self::new(value, self.unit().clone()))
    }

    /// The sum of any number of quantities, in `unit`. The sum of none is zero.
    pub fn sum<'a>(
        all: impl IntoIterator<Item = &'a Self>,
        unit: Unit,
        budget: &mut WorkBudget,
    ) -> Result<Self, UnitError> {
        let mut total = Self::new(Rational::from_integer(0.into()), unit);
        for one in all {
            total = total.plus(one, budget)?;
        }
        Ok(total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{budget, of};

    #[test]
    fn quantities_that_fit_are_added_exactly() {
        let sum = of("5", "kg").plus(&of("500", "g"), &mut budget());
        assert_eq!(sum, Ok(of("5.5", "kg")));
        let left = of("5", "kg").minus(&of("5500", "g"), &mut budget());
        assert_eq!(left, Ok(of("-0.5", "kg")));
        // three thirds of a kilogram are a kilogram
        let third = |above: i64| {
            let value = Rational::new(above.into(), 3.into(), &mut budget()).expect("a fraction");
            Quantity::new(value, of("1", "kg").unit().clone())
        };
        assert_eq!(third(1).plus(&third(2), &mut budget()), Ok(of("1", "kg")));
        let all = [of("1", "kg"), of("1", "t"), of("1", "g")];
        let unit = of("1", "g").unit().clone();
        assert_eq!(
            Quantity::sum(&all, unit, &mut budget()),
            Ok(of("1001001", "g"))
        );
    }

    #[test]
    fn what_does_not_fit_is_refused() {
        for (one, other) in [("kg", "L"), ("item", "share"), ("item", "%"), ("J", "Nm")] {
            let sum = of("5", one).plus(&of("3", other), &mut budget());
            assert!(
                matches!(sum, Err(UnitError::Incompatible { .. })),
                "{one} and {other}"
            );
        }
        let warm = of("20", "\u{b0}C").plus(&of("20", "\u{b0}C"), &mut budget());
        assert!(matches!(warm, Err(UnitError::ReadingOrDifference(_))));
    }
}
