//! Cash reconciliation: the qualified position and rows on each side are compared, and the exact signed difference stays,
//! whether or not a tolerance classes it as small.

use vimbai_common::Money;

pub use crate::reconciliation::tolerances::{classify, Classified};

pub fn reconcile(book: &Money, bank: &Money, tolerance: Option<&Money>) -> Classified {
    classify(&bank.minus(book), tolerance)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_signed_difference_is_kept() {
        let money = |text: &str| Money::parse(text).unwrap();
        let result = reconcile(&money("100.05"), &money("100"), Some(&money("0.10")));
        assert_eq!(result.difference, money("-0.05"));
        assert!(result.within_tolerance);
    }
}
