//! Recognising a prepayment: only the part that buys future benefit becomes an asset; what is used now is expensed
//! separately.

use vimbai_common::Money;

pub fn split(paid: &Money, future_share: &Money) -> (Money, Money) {
    let asset = paid.times(future_share).round_half_up(2);
    (asset.clone(), paid.minus(&asset))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_use_is_expensed() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            split(&money("1200"), &money("0.75")),
            (money("900"), money("300"))
        );
    }
}
