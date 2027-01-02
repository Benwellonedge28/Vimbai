//! The organisation boundary a Book sits inside. Records never cross it: a report, a search or a copy for one
//! organisation holds only its own Books.

use crate::errors::BookError;

pub fn same_boundary(
    book_organisation: Option<&str>,
    asking_organisation: Option<&str>,
) -> Result<(), BookError> {
    if book_organisation == asking_organisation {
        Ok(())
    } else {
        Err(BookError::Unauthorized(
            "This Book is outside the organisation asking.".into(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn another_organisations_book_is_outside() {
        assert!(same_boundary(Some("coop"), Some("coop")).is_ok());
        assert!(same_boundary(Some("coop"), Some("bank")).is_err());
        assert!(same_boundary(None, Some("coop")).is_err());
    }
}
