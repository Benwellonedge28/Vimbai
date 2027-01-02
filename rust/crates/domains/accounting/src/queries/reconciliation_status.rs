//! Reconciliation status: the source comparisons, the exact residual, the coverage and the mismatches still open are
//! reported apart.

use vimbai_common::Money;

pub struct Status {
    pub compared: usize,
    pub residual: Money,
    pub coverage_complete: bool,
    pub unresolved: Vec<String>,
}

pub fn reconciled(status: &Status) -> bool {
    status.residual.is_zero() && status.coverage_complete && status.unresolved.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_coverage_is_not_reconciled() {
        let status = Status {
            compared: 10,
            residual: Money::zero(),
            coverage_complete: false,
            unresolved: vec![],
        };
        assert!(!reconciled(&status));
    }
}
