//! How large a variance may be and still be called reconciled. The edge only classifies; it never changes the variance.

use vimbai_common::Money;

use crate::control_accounts::variance::Variance;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReconciliationPolicy {
    pub tolerance: Money,
    /// Whether a variance exactly at the tolerance is within it.
    pub inclusive: bool,
}

impl ReconciliationPolicy {
    /// The rule the control account service shipped with: under a cent either way, the cent itself outside.
    pub fn shipped() -> Self {
        Self {
            tolerance: Money::parse("0.01").expect("a cent parses"),
            inclusive: false,
        }
    }

    pub fn within(&self, variance: &Variance) -> bool {
        let size = variance.magnitude();
        size < self.tolerance || (self.inclusive && size == self.tolerance)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_edge_decides_a_variance_exactly_at_the_tolerance() {
        let cent = Variance::between(
            "USD",
            &Money::parse("10.01").unwrap(),
            &Money::parse("10").unwrap(),
        );
        assert!(!ReconciliationPolicy::shipped().within(&cent));
        assert!(ReconciliationPolicy {
            inclusive: true,
            ..ReconciliationPolicy::shipped()
        }
        .within(&cent));
    }
}
