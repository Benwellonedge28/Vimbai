//! The foundation's invariants, checked on one Book: a legacy tier is kept exactly, a profile is explicit or absent, and
//! neither says anything about who may act or what they paid for.

use super::book::{Book, Provenance};
use super::book_type::Classification;
use crate::errors::BookError;

/// Check one Book against the foundation's rules.
pub fn check(book: &Book) -> Result<(), BookError> {
    match (&book.descriptor.classification, book.provenance) {
        (Classification::Unresolved { .. }, Provenance::NoneRecorded) => Ok(()),
        (Classification::Unresolved { .. }, _) => Err(BookError::InvalidDescriptor(
            "An unresolved Book cannot say where its profile came from.".into(),
        )),
        (Classification::Resolved { .. }, Provenance::NoneRecorded) => {
            Err(BookError::InvalidDescriptor(
                "A Book with a profile has to say where the profile came from.".into(),
            ))
        }
        (Classification::Resolved { edition, .. }, _) if *edition == 0 => Err(
            BookError::UnsupportedEdition("A profile edition counts from 1.".into()),
        ),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::book_type::BookTypeId;
    use serde_json::json;

    #[test]
    fn a_book_passes_when_its_profile_and_its_provenance_agree() {
        let legacy =
            Book::from_record(&json!({"id": "b", "tier": "group", "owner_user_id": "u"})).unwrap();
        assert!(check(&legacy).is_ok());
        let mut wrong = legacy.clone();
        wrong.provenance = Provenance::ApprovedMapping;
        assert!(check(&wrong).is_err());
        let mut typed = legacy;
        typed.descriptor.classification = Classification::Resolved {
            profile: BookTypeId::Hustle,
            edition: 1,
        };
        assert!(check(&typed).is_err(), "a profile with no provenance");
        typed.provenance = Provenance::ChosenAtOpening;
        assert!(check(&typed).is_ok());
    }
}
