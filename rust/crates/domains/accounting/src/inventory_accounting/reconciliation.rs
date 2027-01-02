//! Reconciling inventory: exact layers are matched to ledger identities at compatible cuts. Equal totals are not enough.

use vimbai_common::Money;

pub fn unmatched<'a>(layers: &[(&'a str, Money)], ledger: &[(&str, Money)]) -> Vec<&'a str> {
    layers
        .iter()
        .filter(|(id, amount)| {
            !ledger
                .iter()
                .any(|(other, value)| other == id && value == amount)
        })
        .map(|(id, _)| *id)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_totals_can_hide_a_mismatch() {
        let money = |text: &str| Money::parse(text).unwrap();
        let layers = [("L1", money("10")), ("L2", money("20"))];
        assert_eq!(
            unmatched(&layers, &[("L1", money("20")), ("L2", money("10"))]),
            vec!["L1", "L2"]
        );
        assert!(unmatched(&layers, &[("L1", money("10")), ("L2", money("20"))]).is_empty());
    }
}
