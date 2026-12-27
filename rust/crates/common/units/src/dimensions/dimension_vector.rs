//! Dimensions with their powers, and how they combine.

use std::collections::BTreeMap;

use super::Dimension;
use crate::UnitError;

/// A speed is length to the power 1 and time to the power −1. A power of zero is never kept, so each combination has one form.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct DimensionVector(BTreeMap<Dimension, i8>);

impl DimensionVector {
    /// Reads `M L2 T-2`, or `M co2e`.
    pub(crate) fn read(text: &str) -> Result<Self, UnitError> {
        let mut all = Self::default();
        for word in text.split_whitespace() {
            // only the seven letters carry a power, because a word of its own may end in a digit
            let letter = word.get(..1).unwrap_or_default();
            let power = word.get(1..).unwrap_or_default();
            let (name, power) = if letter.chars().all(|one| one.is_ascii_uppercase()) {
                let power = if power.is_empty() { "1" } else { power };
                (
                    letter,
                    power.parse().map_err(|_| UnitError::InvalidExponent)?,
                )
            } else {
                (word, 1)
            };
            all.add(Dimension::read(name), power)?;
        }
        Ok(all)
    }

    /// For something that is only ever counted.
    pub(crate) fn of_its_own(name: &str) -> Self {
        Self([(Dimension::Distinct(name.to_owned()), 1)].into())
    }

    fn add(&mut self, dimension: Dimension, power: i8) -> Result<(), UnitError> {
        let now = self.power_of(&dimension);
        let sum = now.checked_add(power).ok_or(UnitError::InvalidExponent)?;
        if sum == 0 {
            self.0.remove(&dimension);
        } else {
            self.0.insert(dimension, sum);
        }
        Ok(())
    }

    pub fn power_of(&self, dimension: &Dimension) -> i8 {
        self.0.get(dimension).copied().unwrap_or(0)
    }

    /// True for a plain number, such as a percentage.
    pub fn is_none(&self) -> bool {
        self.0.is_empty()
    }

    /// This, combined with `other` to a power.
    pub fn with(&self, other: &Self, power: i8) -> Result<Self, UnitError> {
        let mut all = self.clone();
        for (dimension, theirs) in &other.0 {
            let raised = theirs
                .checked_mul(power)
                .ok_or(UnitError::InvalidExponent)?;
            all.add(dimension.clone(), raised)?;
        }
        Ok(all)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(text: &str) -> DimensionVector {
        DimensionVector::read(text).expect("dimensions")
    }

    #[test]
    fn dimensions_combine_and_cancel() {
        assert_eq!(of("L").with(&of("L"), 1), Ok(of("L2")));
        assert_eq!(of("L").with(&of("T"), -1), Ok(of("L T-1")));
        assert_ne!(of("L"), of("T"));
        let none = of("M L2").with(&of("L2 M"), -1).expect("combined");
        assert!(none.is_none());
        assert_eq!(of("M L2 T-2").power_of(&Dimension::Time), -2);
    }

    #[test]
    fn counts_of_different_things_are_different() {
        assert_ne!(of("item"), of("share"));
        assert_ne!(of("M"), of("M co2e"));
        assert_ne!(of("M L2 T-2"), of("M L2 T-2 torque"));
    }

    #[test]
    fn a_power_that_is_too_large_is_refused() {
        let high = of("L100");
        assert_eq!(high.with(&high, 1), Err(UnitError::InvalidExponent));
        assert_eq!(high.with(&high, 2), Err(UnitError::InvalidExponent));
        assert!(DimensionVector::read("L1000").is_err());
    }
}
