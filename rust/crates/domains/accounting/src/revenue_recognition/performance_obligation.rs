//! A performance obligation: a distinct identity, the condition for satisfying it, and the exact amount recognised so far.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Obligation {
    pub id: String,
    pub price: Money,
    pub recognised_to_date: Money,
    pub edition: u32,
}

impl Obligation {
    pub fn remaining(&self) -> Money {
        self.price.minus(&self.recognised_to_date)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remaining_is_price_less_recognised() {
        let obligation = Obligation {
            id: "po-1".into(),
            price: Money::parse("1200").unwrap(),
            recognised_to_date: Money::parse("500").unwrap(),
            edition: 3,
        };
        assert_eq!(obligation.remaining(), Money::parse("700").unwrap());
    }
}
