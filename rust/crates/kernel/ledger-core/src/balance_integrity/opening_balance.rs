//! An opening balance must be shown, at the point the period starts. An opening nobody has shown is unknown, not zero.

use vimbai_common::Money;

use crate::foundation::errors::LedgerError;

#[derive(Debug, PartialEq, Eq)]
pub struct Opening {
    pub account: String,
    pub at_entry: u64,
    pub amount: Option<Money>,
}

pub fn opening(given: &Opening, period_starts_after: u64) -> Result<&Money, LedgerError> {
    if given.at_entry != period_starts_after {
        return Err(LedgerError::IncomparableCut);
    }
    given
        .amount
        .as_ref()
        .ok_or(LedgerError::BalanceDiscrepancy {
            account: given.account.clone(),
            currency: String::new(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unshown_opening_is_not_zero_and_one_from_another_point_does_not_count() {
        let known = Opening {
            account: "1000".into(),
            at_entry: 40,
            amount: Some(Money::parse("7").unwrap()),
        };
        assert_eq!(opening(&known, 40), Ok(&Money::parse("7").unwrap()));
        assert!(opening(&known, 41).is_err());
        assert!(opening(
            &Opening {
                amount: None,
                ..known
            },
            40
        )
        .is_err());
    }
}
