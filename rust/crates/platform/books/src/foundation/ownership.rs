//! Who a Book belongs to, as Tenancy says. The Books engine reads that evidence and never writes a second ownership
//! relation of its own.

use super::identity::BookId;
use crate::errors::BookError;

/// Tenancy's answer about a Book: the organisation that owns it, if any, and the owner within.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnershipEvidence {
    pub book: BookId,
    pub organisation: Option<String>,
    pub owner_user: String,
    /// Whether the evidence came from Tenancy rather than a client or a cached copy.
    pub from_tenancy: bool,
}

impl OwnershipEvidence {
    /// The owner to act on, only from Tenancy's own evidence about this Book.
    pub fn owner_of(&self, book: &BookId) -> Result<&str, BookError> {
        if !self.from_tenancy {
            return Err(BookError::IncompleteEvidence(
                "Who owns a Book is Tenancy's to say; this evidence did not come from it.".into(),
            ));
        }
        if &self.book != book {
            return Err(BookError::Unauthorized(
                "The evidence is about another Book.".into(),
            ));
        }
        Ok(&self.owner_user)
    }
}

/// History goes with the Book it was recorded in. A new legal entity starts its own Book and takes none of it.
pub fn history_moves_to_new_entity() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_tenancys_evidence_about_this_book_names_its_owner() {
        let book = BookId::parse("b").unwrap();
        let said = OwnershipEvidence {
            book: book.clone(),
            organisation: None,
            owner_user: "u".into(),
            from_tenancy: true,
        };
        assert_eq!(said.owner_of(&book).unwrap(), "u");
        let cached = OwnershipEvidence {
            from_tenancy: false,
            ..said.clone()
        };
        assert!(matches!(
            cached.owner_of(&book),
            Err(BookError::IncompleteEvidence(_))
        ));
        assert!(said.owner_of(&BookId::parse("c").unwrap()).is_err());
        assert!(!history_moves_to_new_entity());
    }
}
