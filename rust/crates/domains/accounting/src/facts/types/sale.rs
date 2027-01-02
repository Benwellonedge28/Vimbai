//! A sale: what the owner confirms was delivered or performed, what came back, and the consideration agreed, each in its
//! own field. An order or a quote is not a sale.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sale {
    pub performed_confirmed: bool,
    pub returned: String,
    pub consideration: String,
}

impl Sale {
    /// Consideration less returns, once the owner confirmed performance.
    pub fn recognisable(&self) -> Option<Money> {
        let consideration = Money::parse(&self.consideration).ok()?;
        let returned = Money::parse(&self.returned).ok()?;
        self.performed_confirmed
            .then(|| consideration.minus(&returned))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unconfirmed_sale_recognises_nothing() {
        let sale = Sale {
            performed_confirmed: false,
            returned: "0".into(),
            consideration: "100.00".into(),
        };
        assert_eq!(sale.recognisable(), None);
        let done = Sale {
            performed_confirmed: true,
            returned: "10.00".into(),
            ..sale
        };
        assert_eq!(done.recognisable(), Some(Money::parse("90.00").unwrap()));
    }
}
