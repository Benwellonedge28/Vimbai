//! A reference to evidence another component holds: who owns it, which Book it is about, which edition of the thing it speaks to, and
//! what it says is true. A reference is not the evidence; the kernel never makes one on its owner's behalf, and never takes one that
//! speaks to another Book or another edition as though it spoke to this one.

use crate::foundation::errors::LedgerError;
use crate::foundation::scope::LedgerScope;
use crate::foundation::versions::StateEdition;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvidenceRef {
    /// The component that holds it, such as Security or Accounting.
    pub owner: String,
    pub scope: LedgerScope,
    pub target_edition: StateEdition,
    /// What it asserts, in the owner's words, such as "signed by notary-2027".
    pub asserts: String,
    /// The owner's own reference to it.
    pub reference: String,
}

impl EvidenceRef {
    /// This evidence, if it speaks to this Book at this edition; otherwise a refusal naming why.
    pub fn for_target(
        &self,
        scope: &LedgerScope,
        edition: StateEdition,
    ) -> Result<&Self, LedgerError> {
        scope.require(&self.scope)?;
        if self.target_edition != edition {
            return Err(LedgerError::IncomparableCut);
        }
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identifiers::BookId;

    #[test]
    fn evidence_about_another_book_or_another_edition_does_not_stand_for_this_one() {
        let book = LedgerScope::book(BookId::new("b").unwrap());
        let other = LedgerScope::book(BookId::new("c").unwrap());
        let evidence = EvidenceRef {
            owner: "security".into(),
            scope: book.clone(),
            target_edition: StateEdition(7),
            asserts: "signed".into(),
            reference: "ev-1".into(),
        };
        assert!(evidence.for_target(&book, StateEdition(7)).is_ok());
        assert!(matches!(
            evidence.for_target(&other, StateEdition(7)),
            Err(LedgerError::ScopeMismatch { .. })
        ));
        assert_eq!(
            evidence.for_target(&book, StateEdition(8)),
            Err(LedgerError::IncomparableCut)
        );
    }
}
