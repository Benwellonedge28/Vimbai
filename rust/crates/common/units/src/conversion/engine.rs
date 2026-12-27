//! Between units of the same dimensions.

use vimbai_common::validation::WorkBudget;

use crate::derived::Unit;
use crate::quantities::Quantity;
use crate::UnitError;

/// Every unit has one size, in the basic units of its dimensions. So there is one way from any unit to any other, and two ways can never
/// disagree.
impl Quantity {
    /// Exact. Refused when the two do not measure the same, and for scales that begin at different places, where [`Self::reading`] or
    /// [`Self::difference`] says which is meant.
    pub fn convert(&self, to: &Unit, budget: &mut WorkBudget) -> Result<Self, UnitError> {
        if self.unit() == to {
            return Ok(self.clone());
        }
        for unit in [self.unit(), to] {
            if unit.alone().is_some_and(|one| one.zero.is_some()) {
                self.must_fit(to)?;
                return Err(UnitError::ReadingOrDifference(unit.to_string()));
            }
        }
        self.difference(to, budget)
    }

    /// A rise of 10 °C is a rise of 18 °F.
    pub fn difference(&self, to: &Unit, budget: &mut WorkBudget) -> Result<Self, UnitError> {
        self.must_fit(to)?;
        // the two sizes are combined first, so nothing is rounded on the way
        let factor = self.unit().size().over(to.size(), budget)?;
        Ok(Self::new(self.value().times(&factor, budget)?, to.clone()))
    }

    pub(super) fn must_fit(&self, to: &Unit) -> Result<(), UnitError> {
        if self.unit().dimensions() == to.dimensions() {
            Ok(())
        } else {
            Err(UnitError::Incompatible {
                from: self.unit().to_string(),
                to: to.to_string(),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{budget, of};

    #[test]
    fn known_conversions_are_exact() {
        for (figure, from, answer, to) in [
            ("50", "kg", "50000", "g"),
            ("1", "kWh", "3600000", "J"),
            ("1", "in", "0.0254", "m"),
            ("1", "mi", "1.609344", "km"),
            ("1", "lb", "453.59237", "g"),
            ("1", "ozt", "31.1034768", "g"),
            ("1", "us_customary/gallon", "3.785411784", "L"),
            ("1", "imperial/gallon", "4.54609", "L"),
            ("1", "bbl", "42", "us_customary/gallon"),
            ("1", "ac", "0.40468564224", "ha"),
            ("90", "km/h", "25", "m/s"),
            ("1", "MiB", "1048576", "B"),
            ("1", "MB", "1000000", "B"),
            ("3", "dozen", "36", "item"),
            ("1", "gross", "12", "dozen"),
            ("1", "year", "4", "quarter"),
            ("1", "g/cm^3", "1000", "kg/m^3"),
            ("1", "J/s", "1", "W"),
            ("5", "%", "500", "bp"),
            ("1", "t/ha", "0.1", "kg/m^2"),
            ("1000", "kgCO2e/MWh", "1", "kgCO2e/kWh"),
            ("0.000000125", "kg", "125", "\u{b5}g"),
        ] {
            let to = of("1", to).unit().clone();
            let there = of(figure, from).convert(&to, &mut budget()).expect(from);
            assert_eq!(
                there,
                Quantity::parse(answer, to, &mut budget()).expect("a figure")
            );
            let back = there.convert(of("1", from).unit(), &mut budget());
            assert_eq!(back, Ok(of(figure, from)), "{from} and back");
        }
    }

    #[test]
    fn what_measures_something_else_is_refused() {
        for (from, to) in [
            ("L", "kg"),
            ("Ah", "Wh"),
            ("kW", "kWh"),
            ("bag", "kg"),
            ("box", "item"),
            ("person-day", "person-hour"),
            ("month", "day"),
            ("Hz", "Bq"),
            ("Nm", "J"),
            ("share", "head"),
            ("kg", "kgCO2e"),
            ("\u{b0}", "rad"),
            ("item", "%"),
        ] {
            let answer = of("1", from).convert(of("1", to).unit(), &mut budget());
            assert!(
                matches!(answer, Err(UnitError::Incompatible { .. })),
                "{from} to {to}"
            );
        }
    }

    #[test]
    fn every_unit_of_a_kind_goes_to_every_other_and_back() {
        let all: Vec<_> = crate::registry::bundled().units().cloned().collect();
        for one in &all {
            for other in all.iter().filter(|other| other.kind == one.kind) {
                let unit = |of: &crate::definition::UnitDefinition| {
                    Unit::single(std::sync::Arc::new(of.clone()))
                };
                let start = Quantity::parse("7.3", unit(one), &mut budget()).expect("a figure");
                let there = start.reading(&unit(other), &mut budget()).expect("there");
                assert_eq!(there.reading(&unit(one), &mut budget()), Ok(start));
            }
        }
    }
}
