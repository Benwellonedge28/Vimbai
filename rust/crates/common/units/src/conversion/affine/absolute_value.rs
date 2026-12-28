//! A reading on a scale, as a thermometer gives it.

use vimbai_common::numeric::fractions::Rational;
use vimbai_common::validation::WorkBudget;

use crate::derived::Unit;
use crate::quantities::Quantity;
use crate::UnitError;

impl Quantity {
    /// 0 °C is 273.15 K and 10 °C is 50 °F. For every other unit this is the same as [`Self::convert`].
    pub fn reading(&self, to: &Unit, budget: &mut WorkBudget) -> Result<Self, UnitError> {
        self.must_fit(to)?;
        let zero = |unit: &Unit| {
            unit.alone()
                .and_then(|unit| unit.zero.clone())
                .unwrap_or_else(|| Rational::from_integer(0.into()))
        };
        let basic = self
            .value()
            .times(self.unit().size(), budget)?
            .plus(&zero(self.unit()), budget)?;
        let value = basic.minus(&zero(to), budget)?.over(to.size(), budget)?;
        Ok(Self::new(value, to.clone()))
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::{budget, of};
    use crate::UnitError;

    const C: &str = "\u{b0}C";
    const F: &str = "\u{b0}F";

    #[test]
    fn a_reading_moves_with_the_zero_and_a_difference_does_not() {
        for (figure, from, reading, difference, to) in [
            ("0", C, "273.15", "0", "K"),
            ("1", C, "274.15", "1", "K"),
            ("10", C, "50", "18", F),
            ("-40", C, "-40", "-72", F),
        ] {
            let to = of("1", to).unit().clone();
            let answer =
                |figure| crate::quantities::Quantity::parse(figure, to.clone(), &mut budget());
            let start = of(figure, from);
            assert_eq!(start.reading(&to, &mut budget()), answer(reading));
            assert_eq!(start.difference(&to, &mut budget()), answer(difference));
            assert!(matches!(
                start.convert(&to, &mut budget()),
                Err(UnitError::ReadingOrDifference(_))
            ));
        }
    }
}
