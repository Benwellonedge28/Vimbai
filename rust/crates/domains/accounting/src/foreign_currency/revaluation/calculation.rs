//! Revaluation calculation: the open foreign amount at the closing rate, less its carrying amount in functional currency.
//! Amounts already settled are left out.

use vimbai_common::Money;

pub fn difference(
    open_original: &Money,
    closing_rate: &Money,
    carrying_functional: &Money,
) -> Money {
    open_original.times(closing_rate).minus(carrying_functional)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_open_amount_is_remeasured() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            difference(&money("60"), &money("1.25"), &money("66")),
            money("9")
        );
    }
}
