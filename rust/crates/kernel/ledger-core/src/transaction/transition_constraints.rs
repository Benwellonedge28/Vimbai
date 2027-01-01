//! How an outcome may change. An unknown outcome becomes failed only when the store confirms nothing was applied; it is never marked
//! failed just because no receipt came, and it is never sent again under a new identity.

use crate::foundation::errors::LedgerError;
use crate::transaction::outcome::Outcome;

pub fn settle_unknown(
    store_says_not_applied: bool,
    receipt: Option<String>,
) -> Result<Outcome, LedgerError> {
    match (receipt, store_says_not_applied) {
        (Some(receipt), _) => Ok(Outcome::VerifiedCommitted { receipt }),
        (None, true) => Ok(Outcome::VerifiedNotApplied),
        (None, false) => Err(LedgerError::Unreadable {
            what: "the store's word on what became of the request",
            said: String::new(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_receipt_alone_never_settles_an_unknown_outcome() {
        assert!(settle_unknown(false, None).is_err());
        assert_eq!(settle_unknown(true, None), Ok(Outcome::VerifiedNotApplied));
        assert_eq!(
            settle_unknown(false, Some("r".into())),
            Ok(Outcome::VerifiedCommitted {
                receipt: "r".into()
            })
        );
    }
}
