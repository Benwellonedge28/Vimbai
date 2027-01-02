//! Checking a Book's configuration against its type. A Book whose type is unresolved is checked against no profile:
//! its settings stay as they were, unmapped, rather than being read as Personal's.

use crate::foundation::book_type::{BookTypeId, Classification};

/// The profile a configuration is checked against, if any.
pub fn checked_against(classification: &Classification) -> Option<BookTypeId> {
    classification.profile()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unresolved_book_is_not_checked_as_personal() {
        assert_eq!(
            checked_against(&Classification::Unresolved {
                legacy_tier: Some("group".into())
            }),
            None
        );
        let company = Classification::Resolved {
            profile: BookTypeId::Company,
            edition: 1,
        };
        assert_eq!(checked_against(&company), Some(BookTypeId::Company));
    }
}
