//! Fund balances: the opening balance, releases and what remains restricted, in exact amounts kept apart by currency. An
//! unknown figure stays unknown.

use vimbai_common::Money;

pub fn remaining(opening: Option<&Money>, received: &[Money], released: &[Money]) -> Option<Money> {
    let add = |items: &[Money]| items.iter().fold(Money::zero(), |sum, item| sum.plus(item));
    opening.map(|opening| opening.plus(&add(received)).minus(&add(released)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_opening_leaves_the_balance_unknown() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(remaining(None, &[money("10")], &[]), None);
        assert_eq!(
            remaining(Some(&money("100")), &[money("50")], &[money("30")]),
            Some(money("120"))
        );
    }
}
