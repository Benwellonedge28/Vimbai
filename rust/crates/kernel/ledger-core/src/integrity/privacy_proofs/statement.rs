//! What a privacy-preserving proof would claim, written as a statement before any proof exists: the Book, the position in its history,
//! and the claim, such as "this account's balance is at least X". A statement is not a proof; no provider is approved yet, so none is
//! ever reported as proven.

use crate::foundation::scope::LedgerScope;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Claim {
    BalanceAtLeast {
        account: String,
        currency: String,
        amount: String,
    },
    EntryIncluded {
        entry: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Statement {
    pub scope: LedgerScope,
    pub at_position: u64,
    pub claim: Claim,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProofStanding {
    /// Stated, not proven.
    Unproven,
}

impl Statement {
    pub fn standing(&self) -> ProofStanding {
        ProofStanding::Unproven
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identifiers::BookId;

    #[test]
    fn a_statement_alone_is_never_proven() {
        let statement = Statement {
            scope: LedgerScope::book(BookId::new("b").unwrap()),
            at_position: 10,
            claim: Claim::EntryIncluded { entry: "e1".into() },
        };
        assert_eq!(statement.standing(), ProofStanding::Unproven);
    }
}
