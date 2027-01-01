//! A difference between what a balance should be and what was kept: both figures, the signed difference and why it is thought to have
//! happened. Reporting it changes nothing; any correction is a new entry made by its owner.

use vimbai_common::Money;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    EntryMissing,
    EntryExtra,
    Unknown,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Discrepancy {
    pub account: String,
    pub currency: String,
    pub expected: Money,
    pub kept: Money,
    pub cause: Cause,
}

impl Discrepancy {
    /// Kept less expected: positive when the kept balance is too high.
    pub fn difference(&self) -> Money {
        self.kept.minus(&self.expected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_difference_is_signed_and_exact() {
        let money = |text: &str| Money::parse(text).unwrap();
        let gap = Discrepancy {
            account: "1000".into(),
            currency: "USD".into(),
            expected: money("10.000001"),
            kept: money("10"),
            cause: Cause::Unknown,
        };
        assert_eq!(gap.difference(), money("-0.000001"));
    }
}
