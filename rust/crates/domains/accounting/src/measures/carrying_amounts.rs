//! Carrying amounts as measures: the recognition basis and committed carrying adjustments. The current market value never
//! becomes the carrying amount; the query's reading is shared.

pub use crate::queries::carrying_amounts::{reported, Carrying};

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_common::Money;

    #[test]
    fn carrying_fifty_and_estimate_seventy_stay_distinct() {
        let money = |text: &str| Money::parse(text).unwrap();
        let carrying = Carrying {
            amount: money("50"),
            basis: "cost".into(),
            market_estimate: Some(money("70")),
        };
        assert_eq!(reported(&carrying), &money("50"));
    }
}
