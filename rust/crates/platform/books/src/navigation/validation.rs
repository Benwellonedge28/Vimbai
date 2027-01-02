//! Checking a saved destination (a link, a pinned screen) before it is opened: it is for this Book and for a schema the
//! app still reads. One for another Book, or an old layout, is refused rather than opened somewhere else.

use crate::errors::BookError;
use crate::foundation::identity::BookId;

pub fn check(
    destination_book: &BookId,
    current_book: &BookId,
    schema: u32,
    supported: &[u32],
) -> Result<(), BookError> {
    if destination_book != current_book {
        return Err(BookError::Unauthorized(
            "This link is for another Book.".into(),
        ));
    }
    if !supported.contains(&schema) {
        return Err(BookError::UnsupportedEdition(
            "This link is from an older version of the app.".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_foreign_or_obsolete_destination_is_refused() {
        let a = BookId::parse("a").unwrap();
        assert!(check(&a, &a, 2, &[2]).is_ok());
        assert!(check(&BookId::parse("b").unwrap(), &a, 2, &[2]).is_err());
        assert!(check(&a, &a, 1, &[2]).is_err());
    }
}
