//! A collection: its id, the Book and owner it belongs to, and the records in it.

use std::collections::BTreeSet;

use crate::errors::BookError;
use crate::foundation::identity::BookId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Collection {
    pub id: String,
    pub book: BookId,
    pub owner: String,
    pub records: BTreeSet<String>,
    pub edition: u32,
}

impl Collection {
    pub fn new(id: &str, book: &BookId, owner: &str) -> Self {
        Collection {
            id: id.to_owned(),
            book: book.clone(),
            owner: owner.to_owned(),
            records: BTreeSet::new(),
            edition: 1,
        }
    }

    /// A collection can be carried into another Book only if it is the same Book; a new Company starts empty.
    pub fn carry_into(&self, book: &BookId) -> Result<&Collection, BookError> {
        if &self.book == book {
            Ok(self)
        } else {
            Err(BookError::Unauthorized(
                "A collection stays with its own Book.".into(),
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_company_does_not_inherit_a_collection() {
        let old = BookId::parse("sole-trader").unwrap();
        let receipts = Collection::new("receipts", &old, "rudo");
        assert!(receipts.carry_into(&old).is_ok());
        assert!(receipts
            .carry_into(&BookId::parse("company").unwrap())
            .is_err());
    }
}
