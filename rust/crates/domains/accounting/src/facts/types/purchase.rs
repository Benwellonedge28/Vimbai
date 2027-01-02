//! A purchase: quantities received and accepted, and the price basis, kept apart from what was ordered or billed.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Purchase {
    pub ordered: String,
    pub received: String,
    pub accepted: String,
    pub unit_price: String,
    pub billed: String,
}

impl Purchase {
    /// The cost of what was accepted, at the agreed price; not what was ordered, not what was billed.
    pub fn accepted_cost(&self) -> Result<Money, String> {
        let accepted = Money::parse(&self.accepted).map_err(|error| error.to_string())?;
        let price = Money::parse(&self.unit_price).map_err(|error| error.to_string())?;
        Ok(accepted.times(&price))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cost_follows_what_was_accepted() {
        let purchase = Purchase {
            ordered: "10".into(),
            received: "9".into(),
            accepted: "8".into(),
            unit_price: "2.50".into(),
            billed: "25.00".into(),
        };
        assert_eq!(
            purchase.accepted_cost().unwrap(),
            Money::parse("20.00").unwrap()
        );
    }
}
