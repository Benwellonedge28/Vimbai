//! Where a reclassification moves an amount from: the account, currency and classification edition, and how much may be moved.

use vimbai_common::Money;

use crate::foundation::errors::LedgerError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub account: String,
    pub currency: String,
    pub classification_edition: u32,
    pub eligible: Money,
}

impl Source {
    pub fn may_move(&self, amount: &Money) -> Result<(), LedgerError> {
        if amount.is_negative() || amount.is_zero() || *amount > self.eligible {
            return Err(LedgerError::CoverageMismatch);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_more_than_the_eligible_amount_is_moved() {
        let m = |text: &str| Money::parse(text).unwrap();
        let from = Source {
            account: "6100".into(),
            currency: "USD".into(),
            classification_edition: 2,
            eligible: m("50"),
        };
        assert!(from.may_move(&m("50")).is_ok());
        assert!(from.may_move(&m("50.000001")).is_err());
        assert!(from.may_move(&m("0")).is_err());
    }
}
