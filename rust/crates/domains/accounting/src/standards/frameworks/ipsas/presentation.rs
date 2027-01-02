//! IPSAS presentation: fund and financial classes map to approved presentation authorities, and the budget, the actual
//! figures and basis differences stay identifiable.

use vimbai_common::Money;

pub struct BudgetComparison {
    pub budget: Money,
    pub actual: Money,
    pub basis_difference: Money,
}

impl BudgetComparison {
    /// The variance after taking out the difference that comes from budgeting on another basis.
    pub fn variance(&self) -> Money {
        self.actual
            .minus(&self.basis_difference)
            .minus(&self.budget)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basis_differences_stay_visible() {
        let comparison = BudgetComparison {
            budget: Money::parse("1000").unwrap(),
            actual: Money::parse("1100").unwrap(),
            basis_difference: Money::parse("60").unwrap(),
        };
        assert_eq!(comparison.variance(), Money::parse("40").unwrap());
    }
}
