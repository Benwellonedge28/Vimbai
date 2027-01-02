//! Standard costing: the period's approved standards by effective revision. Actual cost and the variance are reported
//! separately.

use vimbai_common::Money;

pub fn compare(standard: &Money, actual: &Money) -> (Money, Money, Money) {
    (standard.clone(), actual.clone(), actual.minus(standard))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actual_and_variance_are_separate() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(compare(&money("100"), &money("112")).2, money("12"));
    }
}
