//! Exceptions: unpaired, ambiguous, a gap in coverage and an amount mismatch are different states, even when the measured
//! difference is zero.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Exception {
    Unpaired,
    Ambiguous(usize),
    CoverageGap(String),
    AmountMismatch(Money),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_difference_does_not_merge_kinds() {
        let missing = Exception::Unpaired;
        let ambiguous = Exception::Ambiguous(2);
        assert_ne!(missing, ambiguous);
        assert_ne!(
            Exception::AmountMismatch(Money::zero()),
            Exception::Unpaired
        );
    }
}
