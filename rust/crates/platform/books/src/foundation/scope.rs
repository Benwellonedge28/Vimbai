//! The boundary of a Book: the Book, the organisation it belongs to and the entity it keeps accounts for. Editing the
//! Book's metadata never changes who owns it.

use super::identity::BookId;
use crate::errors::BookError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Boundary {
    pub book: BookId,
    pub organisation: Option<String>,
    /// The person or entity whose economic life the Book records.
    pub legal_owner: String,
}

impl Boundary {
    /// Apply a metadata edit. An edit that would change the organisation or the legal owner is refused: those move only
    /// through the owner's own process.
    pub fn with_metadata_edit(&self, edited: &Boundary) -> Result<Boundary, BookError> {
        if edited.book != self.book {
            return Err(BookError::InvalidDescriptor(
                "An edit cannot move to another Book.".into(),
            ));
        }
        if edited.organisation != self.organisation || edited.legal_owner != self.legal_owner {
            return Err(BookError::Unauthorized(
                "Who owns a Book does not change by editing its details.".into(),
            ));
        }
        Ok(edited.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_edit_cannot_hand_the_book_to_someone_else() {
        let book = Boundary {
            book: BookId::parse("b").unwrap(),
            organisation: Some("org".into()),
            legal_owner: "Rudo".into(),
        };
        let mut moved = book.clone();
        moved.legal_owner = "Someone else".into();
        assert!(matches!(
            book.with_metadata_edit(&moved),
            Err(BookError::Unauthorized(_))
        ));
        assert_eq!(book.with_metadata_edit(&book.clone()).unwrap(), book);
    }
}
