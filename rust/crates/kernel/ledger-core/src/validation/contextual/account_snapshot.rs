//! The account facts a validation used, as read at one edition for one Book. A snapshot of another Book's account is refused.

use crate::foundation::errors::LedgerError;
use crate::foundation::scope::LedgerScope;
use crate::foundation::versions::StateEdition;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountSnapshot {
    pub scope: LedgerScope,
    pub account: String,
    pub edition: StateEdition,
    pub open: bool,
}

impl AccountSnapshot {
    pub fn for_account(&self, scope: &LedgerScope, account: &str) -> Result<&Self, LedgerError> {
        self.scope.require(scope)?;
        if self.account != account {
            return Err(LedgerError::Unreadable {
                what: "the account asked about",
                said: self.account.clone(),
            });
        }
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::scope;

    #[test]
    fn a_snapshot_answers_only_for_its_own_account_in_its_own_book() {
        let snap = AccountSnapshot {
            scope: scope("b"),
            account: "1000".into(),
            edition: StateEdition(2),
            open: true,
        };
        assert!(snap.for_account(&scope("b"), "1000").is_ok());
        assert!(snap.for_account(&scope("c"), "1000").is_err());
        assert!(snap.for_account(&scope("b"), "2000").is_err());
    }
}
