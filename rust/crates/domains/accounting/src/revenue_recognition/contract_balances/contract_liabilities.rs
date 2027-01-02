//! Contract liabilities: consideration received or due before the work is done, tracked apart from revenue recognised.

use vimbai_common::Money;

pub fn balance(received_or_due: &Money, earned: &Money) -> Money {
    received_or_due.minus(earned).max_zero()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_advance_is_a_liability_until_earned() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(balance(&money("900"), &money("300")), money("600"));
    }
}
