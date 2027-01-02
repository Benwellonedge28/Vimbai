//! Where Books keeps its Book records. A create has an outcome the caller can rely on: durable and readable by the same
//! operation, or said not to be. A Book's record is reconciled by its own id, owner and source edition; equal counts
//! or matching names never stand in for a broken link.

use super::Outcome;
use crate::errors::BookError;
use crate::foundation::identity::BookId;

/// A stored Book record, as the repository holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredBook {
    pub id: BookId,
    pub owner: String,
    pub source_edition: u32,
}

pub trait BookRepository {
    /// Create a Book record. A Qualified answer means it is durable.
    fn create(&mut self, book: &StoredBook) -> Outcome<()>;
    fn find(&self, id: &BookId) -> Option<StoredBook>;
}

/// Create a Book and read it back in the same operation. A create that answered yes and cannot be read is not done.
pub fn create_and_confirm<R: BookRepository + ?Sized>(
    repository: &mut R,
    book: &StoredBook,
) -> Result<(), BookError> {
    match repository.create(book) {
        Outcome::Qualified(()) => match repository.find(&book.id) {
            Some(found) if reconciles(book, &found) => Ok(()),
            Some(_) => Err(BookError::Conflict(format!(
                "Book {} was stored with another owner or edition.",
                book.id
            ))),
            None => Err(BookError::UnknownOutcome(format!(
                "Book {} was reported created but cannot be read back.",
                book.id
            ))),
        },
        Outcome::Unavailable(why) => Err(BookError::CapabilityUnavailable(why)),
        Outcome::Unqualified(why) | Outcome::Unresolved(why) => Err(BookError::UnknownOutcome(why)),
    }
}

/// Whether two records are the same Book: the same id, owner and source edition.
pub fn reconciles(expected: &StoredBook, found: &StoredBook) -> bool {
    expected == found
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[derive(Default)]
    struct Memory {
        books: BTreeMap<BookId, StoredBook>,
        lose_writes: bool,
    }
    impl BookRepository for Memory {
        fn create(&mut self, book: &StoredBook) -> Outcome<()> {
            if !self.lose_writes {
                self.books.insert(book.id.clone(), book.clone());
            }
            Outcome::Qualified(())
        }
        fn find(&self, id: &BookId) -> Option<StoredBook> {
            self.books.get(id).cloned()
        }
    }

    #[test]
    fn a_yes_that_cannot_be_read_back_is_not_a_create() {
        let book = StoredBook {
            id: BookId::parse("b").unwrap(),
            owner: "u".into(),
            source_edition: 1,
        };
        assert!(create_and_confirm(&mut Memory::default(), &book).is_ok());
        let mut lossy = Memory {
            lose_writes: true,
            ..Memory::default()
        };
        assert!(matches!(
            create_and_confirm(&mut lossy, &book),
            Err(BookError::UnknownOutcome(_))
        ));
        let other_owner = StoredBook {
            owner: "v".into(),
            ..book.clone()
        };
        assert!(!reconciles(&book, &other_owner));
    }
}
