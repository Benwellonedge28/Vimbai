//! Retained earnings in equity: the results of closed periods and governed distributions, each its own immutable effect.

use vimbai_common::Money;

pub fn balance(opening: &Money, closed_results: &[Money], distributions: &[Money]) -> Money {
    let results = closed_results
        .iter()
        .fold(Money::zero(), |sum, amount| sum.plus(amount));
    let paid = distributions
        .iter()
        .fold(Money::zero(), |sum, amount| sum.plus(amount));
    opening.plus(&results).minus(&paid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn results_and_distributions_are_separate() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            balance(&money("700"), &[money("300")], &[money("100")]),
            money("900")
        );
    }
}
