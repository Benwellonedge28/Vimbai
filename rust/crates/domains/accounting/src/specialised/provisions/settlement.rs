//! Settling a provision: a verified settlement is applied once, and any difference from the provision goes through the
//! current period under the approved treatment. The original recognition is not changed.

use std::collections::BTreeSet;

use vimbai_common::Money;

#[derive(Default)]
pub struct Settlements(BTreeSet<String>);

impl Settlements {
    /// Apply a settlement; the variance (paid less provided) is returned for the current period.
    pub fn settle(
        &mut self,
        settlement: &str,
        provided: &Money,
        paid: &Money,
        verified: bool,
    ) -> Result<Money, String> {
        if !verified {
            return Err("The settlement has not been verified.".into());
        }
        if !self.0.insert(settlement.to_owned()) {
            return Err(format!("{settlement} has already been applied."));
        }
        Ok(paid.minus(provided))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_settlement_is_applied_once_with_its_variance() {
        let money = |text: &str| Money::parse(text).unwrap();
        let mut settlements = Settlements::default();
        assert_eq!(
            settlements
                .settle("s1", &money("600"), &money("650"), true)
                .unwrap(),
            money("50")
        );
        assert!(settlements
            .settle("s1", &money("600"), &money("650"), true)
            .is_err());
        assert!(settlements
            .settle("s2", &money("1"), &money("1"), false)
            .is_err());
    }
}
