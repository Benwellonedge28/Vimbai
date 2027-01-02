//! Aggregating by dimension: when a record appears under two presentation paths it is counted once in the overall total,
//! and the unclassified amount is shown.

use std::collections::BTreeMap;

use vimbai_common::Money;

pub fn overall(records: &[(&str, Money)], paths: &[(&str, &str)]) -> (Money, Money) {
    let amounts: BTreeMap<&str, &Money> =
        records.iter().map(|(id, amount)| (*id, amount)).collect();
    let total = amounts
        .values()
        .fold(Money::zero(), |sum, amount| sum.plus(amount));
    let unclassified = amounts
        .iter()
        .filter(|(id, _)| !paths.iter().any(|(record, _)| record == *id))
        .fold(Money::zero(), |sum, (_, amount)| sum.plus(amount));
    (total, unclassified)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_in_two_groups_counts_once() {
        let money = |text: &str| Money::parse(text).unwrap();
        let (total, unclassified) = overall(
            &[("A", money("10")), ("B", money("5")), ("C", money("2"))],
            &[("A", "region"), ("A", "product"), ("B", "region")],
        );
        assert_eq!((total, unclassified), (money("17"), money("2")));
    }
}
