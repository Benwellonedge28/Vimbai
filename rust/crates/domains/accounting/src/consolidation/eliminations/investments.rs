//! Eliminating investments in subsidiaries against their equity, at group level, from the approved ownership and
//! valuations. The member's investment record is left as it is.

use vimbai_common::Money;

pub fn eliminate(investment: &Money, share: &Money, subsidiary_equity: &Money) -> (Money, Money) {
    let acquired_equity = subsidiary_equity.times(share);
    (investment.clone(), investment.minus(&acquired_equity))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_difference_is_left_for_goodwill() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            eliminate(&money("1000"), &money("0.8"), &money("1000")),
            (money("1000"), money("200"))
        );
    }
}
