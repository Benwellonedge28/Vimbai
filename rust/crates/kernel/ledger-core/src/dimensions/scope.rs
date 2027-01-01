//! Which Books a dimension may be used in. A dimension set up for an organisation is not thereby open to every Book in it; it is open to
//! the Books it names.

use std::collections::BTreeSet;

use crate::foundation::errors::LedgerError;
use crate::foundation::scope::LedgerScope;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DimensionScope {
    pub key: String,
    pub books: BTreeSet<String>,
}

impl DimensionScope {
    pub fn open_to(&self, book: &LedgerScope) -> Result<(), LedgerError> {
        if self.books.contains(book.book.as_str()) {
            Ok(())
        } else {
            Err(LedgerError::ScopeMismatch {
                expected: self.key.clone(),
                found: book.book.to_string(),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identifiers::BookId;

    #[test]
    fn a_dimension_is_open_only_to_the_books_it_names() {
        let scope = DimensionScope {
            key: "department".into(),
            books: BTreeSet::from(["b1".to_owned()]),
        };
        assert!(scope
            .open_to(&LedgerScope::book(BookId::new("b1").unwrap()))
            .is_ok());
        assert!(scope
            .open_to(&LedgerScope::book(BookId::new("b2").unwrap()))
            .is_err());
    }
}
