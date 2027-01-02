//! Checking an organisation link before it is used: it names a Book and an organisation that exist, it is applied, and
//! it does not ask to move an owner or a grant.

use crate::errors::BookError;

pub fn check(
    book_exists: bool,
    organisation_exists: bool,
    applied: bool,
    moves_owner_or_grant: bool,
) -> Result<(), BookError> {
    if !book_exists || !organisation_exists {
        return Err(BookError::InvalidDescriptor(
            "The link names a Book or organisation that does not exist.".into(),
        ));
    }
    if moves_owner_or_grant {
        return Err(BookError::Unauthorized(
            "Linking to an organisation cannot move an owner or a grant.".into(),
        ));
    }
    if !applied {
        return Err(BookError::UnknownOutcome(
            "The link has not been applied yet.".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_that_moves_an_owner_is_refused() {
        assert!(check(true, true, true, false).is_ok());
        assert!(check(true, true, true, true).is_err());
        assert!(check(true, false, true, false).is_err());
    }
}
