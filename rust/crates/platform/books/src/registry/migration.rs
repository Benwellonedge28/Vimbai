//! Moving an older Book onto a profile: one Book at a time, by a mapping someone approved, keeping the tier it was opened
//! with, its id and the point in its history the mapping was decided at. Nothing is migrated in bulk by a rule.

use serde_json::{json, Value};

use crate::errors::BookError;
use crate::foundation::book::Book;
use crate::foundation::book_type::{BookTypeId, Classification};
use crate::types::compatibility;

/// One approved mapping, for one Book.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApprovedMapping {
    pub book: String,
    pub profile: BookTypeId,
    pub approved_by: String,
    /// The Book's sync sequence when the mapping was approved.
    pub source_cutoff: i64,
}

/// The fields to write on the Book's record for the mapping. The tier stays on the record beside the new profile.
pub fn apply(book: &Book, mapping: &ApprovedMapping) -> Result<Value, BookError> {
    if mapping.book != book.descriptor.id.as_str() {
        return Err(BookError::Unauthorized(
            "The mapping was approved for another Book.".into(),
        ));
    }
    if mapping.approved_by.trim().is_empty() {
        return Err(BookError::IncompleteEvidence(
            "A mapping names who approved it.".into(),
        ));
    }
    let Classification::Unresolved {
        legacy_tier: Some(tier),
    } = &book.descriptor.classification
    else {
        return Err(BookError::Conflict(
            "This Book already has a profile, or no tier to map from.".into(),
        ));
    };
    let profile = compatibility::approved(tier, mapping.profile)?;
    Ok(json!({
        "book_type": profile.id(),
        "book_type_edition": crate::types::definition::of(profile).edition,
        "book_type_source": "approved_mapping",
        "book_type_approved_by": mapping.approved_by,
        "book_type_source_cutoff": mapping.source_cutoff,
        "tier": tier,
        "descriptor_revision": book.descriptor.revision + 1,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn legacy(tier: &str) -> Book {
        Book::from_record(&json!({"id": "b-1", "tier": tier, "owner_user_id": "u"})).unwrap()
    }

    #[test]
    fn an_approved_mapping_keeps_the_tier_and_a_wrong_or_repeated_one_is_refused() {
        let mapping = ApprovedMapping {
            book: "b-1".into(),
            profile: BookTypeId::SoleTrader,
            approved_by: "Rudo".into(),
            source_cutoff: 12,
        };
        let fields = apply(&legacy("business"), &mapping).unwrap();
        assert_eq!(fields["tier"], json!("business"));
        assert_eq!(fields["book_type"], json!(BookTypeId::SoleTrader.id()));
        assert!(apply(&legacy("household"), &mapping).is_err());
        let other = ApprovedMapping {
            book: "b-2".into(),
            ..mapping.clone()
        };
        assert!(matches!(
            apply(&legacy("business"), &other),
            Err(BookError::Unauthorized(_))
        ));
        let mut record = json!({"id": "b-1", "owner_user_id": "u"});
        record
            .as_object_mut()
            .unwrap()
            .extend(fields.as_object().unwrap().clone());
        let mapped = Book::from_record(&record).unwrap();
        assert!(matches!(
            apply(&mapped, &mapping),
            Err(BookError::Conflict(_))
        ));
    }
}
