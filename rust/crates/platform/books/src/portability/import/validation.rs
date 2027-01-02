//! Checking an import before it lands: the package is for the Book expected, or for a new Book when importing a copy.

use crate::errors::BookError;
use crate::foundation::identity::BookId;

pub fn check(package_book: &BookId, expected: Option<&BookId>) -> Result<(), BookError> {
    match expected {
        Some(expected) if expected != package_book => Err(BookError::Conflict(
            "This package is for another Book.".into(),
        )),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_package_for_another_book_is_refused() {
        let a = BookId::parse("a").unwrap();
        assert!(check(&a, Some(&a)).is_ok());
        assert!(check(&a, Some(&BookId::parse("b").unwrap())).is_err());
        assert!(check(&a, None).is_ok());
    }
}
