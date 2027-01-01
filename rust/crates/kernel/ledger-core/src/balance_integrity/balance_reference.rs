//! A balance as someone may cite it: the Book, the account, the money and the point in the history it was taken at. A balance without
//! its point in history says nothing checkable.

use crate::balance_integrity::running_balance::BalanceKey;
use crate::foundation::scope::LedgerScope;
use crate::integrity::digest::Digest;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BalanceRef {
    pub scope: LedgerScope,
    pub key: BalanceKey,
    /// The commitment of the last entry counted; none for an empty history.
    pub at: Option<Digest>,
}

impl BalanceRef {
    /// Two citations are of the same balance only at the same point in the same Book's history.
    pub fn same_point(&self, other: &Self) -> bool {
        self.scope == other.scope && self.key == other.key && self.at == other.at
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonicalisation::domain_separation::Purpose;
    use crate::foundation::identifiers::{AccountId, BookId};

    #[test]
    fn a_balance_at_another_point_in_history_is_another_balance() {
        let key = BalanceKey {
            account: AccountId::new("cash").unwrap(),
            currency: "USD".into(),
        };
        let at = |byte| {
            Some(Digest {
                purpose_code: Purpose::Journal.code(),
                bytes: [byte; 32],
            })
        };
        let one = BalanceRef {
            scope: LedgerScope::book(BookId::new("b").unwrap()),
            key,
            at: at(1),
        };
        assert!(one.same_point(&one.clone()));
        assert!(!one.same_point(&BalanceRef {
            at: at(2),
            ..one.clone()
        }));
    }
}
