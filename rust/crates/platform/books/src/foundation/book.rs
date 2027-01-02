//! A Book as the registry holds it, read from its stored record.
//!
//! The canonical id, the profile it was explicitly given (with where that came from), its boundary and its state are
//! held apart from the tier label a client sends and from anything a device has cached. A Book opened before profiles
//! existed keeps its tier exactly as written and is unresolved until an approved mapping says otherwise.

use serde_json::Value;

use super::book_type::{BookTypeId, Classification};
use super::descriptor::Descriptor;
use super::identity::BookId;
use super::scope::Boundary;
use super::state::OperationState;
use crate::errors::BookError;

/// Where a Book's profile came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provenance {
    /// Chosen when the Book was opened.
    ChosenAtOpening,
    /// Set by an approved mapping from a legacy tier.
    ApprovedMapping,
    /// None: the Book has no profile yet.
    NoneRecorded,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Book {
    pub descriptor: Descriptor,
    pub provenance: Provenance,
    pub boundary: Boundary,
    pub state: OperationState,
}

impl Book {
    /// Read a stored Book record. The record's own fields decide; a tier label never decides the profile.
    pub fn from_record(record: &Value) -> Result<Book, BookError> {
        let text = |key: &str| record.get(key).and_then(Value::as_str).unwrap_or_default();
        let id = BookId::parse(text("id"))?;
        let legacy_tier = Some(text("tier"))
            .filter(|tier| !tier.is_empty())
            .map(str::to_owned);
        let (classification, provenance) = match text("book_type") {
            "" => (
                Classification::Unresolved { legacy_tier },
                Provenance::NoneRecorded,
            ),
            named => {
                let profile = BookTypeId::parse(named)?;
                let edition = record
                    .get("book_type_edition")
                    .and_then(Value::as_u64)
                    .and_then(|edition| u32::try_from(edition).ok())
                    .unwrap_or(1);
                let provenance = if text("book_type_source") == "approved_mapping" {
                    Provenance::ApprovedMapping
                } else {
                    Provenance::ChosenAtOpening
                };
                (Classification::Resolved { profile, edition }, provenance)
            }
        };
        let organisation = Some(text("organisation_id"))
            .filter(|one| !one.is_empty())
            .map(str::to_owned);
        let owner = match text("owner_user_id") {
            "" => text("owner_id"),
            owner => owner,
        };
        let state = match text("status") {
            "archived" | "read_only" => OperationState::ReadOnly,
            _ => OperationState::Active,
        };
        Ok(Book {
            descriptor: Descriptor {
                id: id.clone(),
                classification,
                name: text("name").to_owned(),
                revision: record
                    .get("descriptor_revision")
                    .and_then(Value::as_u64)
                    .and_then(|one| u32::try_from(one).ok())
                    .unwrap_or(1),
            },
            provenance,
            boundary: Boundary {
                book: id,
                organisation,
                legal_owner: owner.to_owned(),
            },
            state,
        })
    }

    /// The tier the Book was opened with, exactly as written, when it has one.
    pub fn legacy_tier(&self) -> Option<&str> {
        match &self.descriptor.classification {
            Classification::Unresolved { legacy_tier } => legacy_tier.as_deref(),
            Classification::Resolved { .. } => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_legacy_book_keeps_its_tier_and_stays_unresolved() {
        for tier in ["personal", "household", "group", "business", "nonprofit"] {
            let book = Book::from_record(
                &json!({"id": "b", "name": "N", "tier": tier, "owner_user_id": "u"}),
            )
            .unwrap();
            assert_eq!(book.descriptor.classification.profile(), None, "{tier}");
            assert_eq!(book.legacy_tier(), Some(tier));
            assert_eq!(book.provenance, Provenance::NoneRecorded);
        }
    }

    #[test]
    fn each_launch_profile_is_read_as_itself_with_its_provenance() {
        for profile in BookTypeId::ALL {
            let book = Book::from_record(
                &json!({"id": "b", "name": "N", "tier": "business", "owner_user_id": "u",
                "book_type": profile.id(), "book_type_edition": 2}),
            )
            .unwrap();
            assert_eq!(
                book.descriptor.classification,
                Classification::Resolved {
                    profile,
                    edition: 2
                }
            );
            assert_eq!(book.provenance, Provenance::ChosenAtOpening);
        }
        let unknown = Book::from_record(&json!({"id": "b", "book_type": "vimbai.book.farm"}));
        assert!(matches!(unknown, Err(BookError::ProfileUnknown(_))));
    }
}
