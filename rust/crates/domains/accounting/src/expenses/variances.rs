//! Expense variances: the labour, material and overhead variances cost accounting qualified, exposed here without
//! recomputing them.

pub use crate::cost_accounting::variances::{labour, material, overhead, publish};

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_common::Money;

    #[test]
    fn a_variance_without_a_baseline_stays_missing() {
        assert!(publish(&Money::parse("10").unwrap(), None, &[]).is_err());
    }
}
