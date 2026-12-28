//! Parts of a hundred.

use super::{Ratio, Rational};
use crate::errors::CommonError;
use crate::numeric::decimal::Decimal;
use crate::validation::WorkBudget;

/// A percentage, exact. `12.5` typed by a person could mean twelve and a half per cent or 1250 per cent, so the two ways in
/// have different names.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Percentage(Ratio);

impl Percentage {
    /// From a number of parts in a hundred: `12.5` is 12.5%.
    pub fn from_percent(percent: &Decimal, budget: &mut WorkBudget) -> Result<Self, CommonError> {
        let percent = Rational::from_decimal(percent, budget)?;
        let ratio = percent.over(&hundred(), budget)?;
        Ok(Percentage(Ratio::new(ratio)))
    }

    /// From a ratio: one eighth is 12.5%.
    pub fn from_ratio(ratio: Ratio) -> Self {
        Percentage(ratio)
    }

    /// The number to multiply an amount by: 12.5% is one eighth.
    pub fn ratio(&self) -> &Ratio {
        &self.0
    }

    /// The number to put before a `%` sign: one eighth is 12.5.
    pub fn percent(&self, budget: &mut WorkBudget) -> Result<Rational, CommonError> {
        self.0.value().times(&hundred(), budget)
    }
}

fn hundred() -> Rational {
    Rational::from_integer(100.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::numeric::decimal::parse_decimal;
    use crate::validation::WorkCost;

    #[test]
    fn an_eighth_is_twelve_and_a_half_per_cent_both_ways() {
        let budget = &mut WorkBudget::new(WorkCost {
            work: 10_000,
            bytes: 10_000,
        });
        let eighth = Ratio::new(Rational::new(1.into(), 8.into(), budget).expect("a fraction"));
        let from_ratio = Percentage::from_ratio(eighth.clone());
        let typed = parse_decimal("12.5", budget).expect("a decimal");
        let from_percent = Percentage::from_percent(&typed, budget).expect("fits");
        assert_eq!(from_ratio, from_percent);
        assert_eq!(from_percent.ratio(), &eighth);
        let percent = from_ratio.percent(budget).expect("fits");
        assert_eq!(percent.to_decimal(budget), Ok(typed));
    }
}
