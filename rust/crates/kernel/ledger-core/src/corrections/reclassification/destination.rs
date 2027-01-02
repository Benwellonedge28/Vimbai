//! Where a reclassification moves an amount to: an account the caller names, at its classification edition. The kernel never picks a
//! destination, and moving to the account it came from is not a reclassification.

use crate::corrections::reclassification::source::Source;
use crate::foundation::errors::LedgerError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Destination {
    pub account: String,
    pub classification_edition: u32,
}

pub fn check_destination(from: &Source, to: Option<&Destination>) -> Result<(), LedgerError> {
    let to = to.ok_or(LedgerError::Unreadable {
        what: "the account to move to",
        said: from.account.clone(),
    })?;
    if to.account == from.account {
        return Err(LedgerError::Unreadable {
            what: "another account to move to",
            said: to.account.clone(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_common::Money;

    #[test]
    fn a_destination_is_named_and_is_not_the_source() {
        let from = Source {
            account: "6100".into(),
            currency: "USD".into(),
            classification_edition: 2,
            eligible: Money::parse("5").unwrap(),
        };
        assert!(check_destination(&from, None).is_err());
        assert!(check_destination(
            &from,
            Some(&Destination {
                account: "6100".into(),
                classification_edition: 2
            })
        )
        .is_err());
        assert!(check_destination(
            &from,
            Some(&Destination {
                account: "6200".into(),
                classification_edition: 2
            })
        )
        .is_ok());
    }
}
