//! Amortising a prepayment: one approved slice is consumed per stable posting intent. After an outcome that is not known,
//! the unconsumed balance is left as it was.

use std::collections::BTreeSet;

use vimbai_common::Money;

pub fn consume(
    consumed: &mut BTreeSet<String>,
    balance: &mut Money,
    intent: &str,
    slice: &Money,
    outcome_known: bool,
) -> bool {
    if !outcome_known || consumed.contains(intent) {
        return false;
    }
    consumed.insert(intent.to_owned());
    *balance = balance.minus(slice);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_outcome_leaves_the_balance() {
        let money = |text: &str| Money::parse(text).unwrap();
        let mut consumed = BTreeSet::new();
        let mut balance = money("1200");
        assert!(!consume(
            &mut consumed,
            &mut balance,
            "m1",
            &money("100"),
            false
        ));
        assert_eq!(balance, money("1200"));
        assert!(consume(
            &mut consumed,
            &mut balance,
            "m1",
            &money("100"),
            true
        ));
        assert!(!consume(
            &mut consumed,
            &mut balance,
            "m1",
            &money("100"),
            true
        ));
        assert_eq!(balance, money("1100"));
    }
}
