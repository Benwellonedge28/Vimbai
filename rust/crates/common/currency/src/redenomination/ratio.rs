//! How many of the old made one of the new.

use vimbai_common::Money;

use crate::CurrencyError;

/// So many old units for one new unit, exactly as the law states it. This crate keeps the figure and calculates nothing with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RedenominationRatio(Money);

impl RedenominationRatio {
    pub fn old_units_for_one(old_units: &str) -> Result<Self, CurrencyError> {
        match Money::parse(old_units) {
            Ok(units) if !units.is_zero() && !units.is_negative() => Ok(Self(units)),
            _ => Err(CurrencyError::InvalidRedenomination(format!(
                "{old_units:?} old units"
            ))),
        }
    }

    pub fn old_units(&self) -> &Money {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_figure_is_kept_as_the_law_states_it_and_nothing_is_not_a_ratio() {
        let ratio = RedenominationRatio::old_units_for_one("2498.7242").expect("a ratio");
        assert_eq!(ratio.old_units().to_every_place(), "2498.7242");
        for wrong in ["0", "-1", "", "many"] {
            assert!(
                RedenominationRatio::old_units_for_one(wrong).is_err(),
                "{wrong}"
            );
        }
    }
}
