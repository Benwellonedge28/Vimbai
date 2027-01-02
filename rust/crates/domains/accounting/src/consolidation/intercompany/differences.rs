//! Intercompany differences: timing, exchange, scope and unexplained parts are separated, and whatever is left is shown
//! as its own residual.

use vimbai_common::Money;

pub fn explain(total_difference: &Money, timing: &Money, exchange: &Money, scope: &Money) -> Money {
    total_difference.minus(timing).minus(exchange).minus(scope)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_left_is_unexplained() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            explain(&money("25"), &money("10"), &money("5"), &Money::zero()),
            money("10")
        );
    }
}
