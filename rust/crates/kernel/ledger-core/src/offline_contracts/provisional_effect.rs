//! What a device proposes while offline: the amount and currency it means to post. Until the server confirms it, what actually happened
//! in the ledger is unknown, and it is shown that way.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub struct Provisional {
    pub proposed: Money,
    pub currency: String,
    pub confirmed_receipt: Option<String>,
}

impl Provisional {
    /// The effect in the ledger, if it is known.
    pub fn actual(&self) -> Option<&Money> {
        self.confirmed_receipt.as_ref().map(|_| &self.proposed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fifteen_proposed_is_not_fifteen_posted() {
        let offline = Provisional {
            proposed: Money::parse("15").unwrap(),
            currency: "USD".into(),
            confirmed_receipt: None,
        };
        assert_eq!(offline.actual(), None);
        assert_eq!(offline.proposed, Money::parse("15").unwrap());
    }
}
