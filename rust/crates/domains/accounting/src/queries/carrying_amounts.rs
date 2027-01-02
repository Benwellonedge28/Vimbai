//! Carrying amounts: the assessed carrying amount and its basis, kept apart from any live market estimate.

use vimbai_common::Money;

pub struct Carrying {
    pub amount: Money,
    pub basis: String,
    pub market_estimate: Option<Money>,
}

pub fn reported(carrying: &Carrying) -> &Money {
    &carrying.amount
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_market_estimate_does_not_replace_the_carrying_amount() {
        let money = |text: &str| Money::parse(text).unwrap();
        let carrying = Carrying {
            amount: money("800"),
            basis: "cost less depreciation".into(),
            market_estimate: Some(money("950")),
        };
        assert_eq!(reported(&carrying), &money("800"));
    }
}
