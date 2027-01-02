//! Creating a Book. It needs a chosen Book type, or an older app's tier this engine still accepts; an operation id that
//! makes a retry the same create; and a ready check that gives the same answer every time before the owner is activated.

use crate::contracts::transaction::{self, Progress};
use crate::errors::BookError;
use crate::foundation::book_type::BookTypeId;
use crate::foundation::state::OperationState;
use crate::types::compatibility::LEGACY_TIERS;

/// What a create was asked with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Chosen {
    Profile(BookTypeId),
    LegacyTier(String),
}

/// Read what a create names. Nothing named is refused: a Book is never created as Personal by default.
pub fn chosen(book_type: Option<&str>, tier: Option<&str>) -> Result<Chosen, BookError> {
    match (book_type, tier) {
        (Some(id), _) => Ok(Chosen::Profile(BookTypeId::parse(id)?)),
        (None, Some(tier)) if LEGACY_TIERS.contains(&tier) => {
            Ok(Chosen::LegacyTier(tier.to_owned()))
        }
        (None, Some(tier)) => Err(BookError::ProfileUnknown(format!(
            "{tier} is not a Book type or a tier."
        ))),
        (None, None) => Err(BookError::InvalidDescriptor(
            "Choose a Book type to create a Book.".into(),
        )),
    }
}

/// The operation id a create carries, so a retry after a lost answer is the same create.
pub fn operation_id(client_id: Option<&str>) -> Result<String, BookError> {
    match client_id {
        Some(id) if !id.trim().is_empty() && id.trim() == id => Ok(id.to_owned()),
        Some(_) => Err(BookError::InvalidDescriptor(
            "An operation id has nothing around it.".into(),
        )),
        None => Ok(vimbai_common::ids::service_id()),
    }
}

/// Whether the owner may be activated: only once the Book and its owner are both durable.
pub fn ready(progress: Progress) -> bool {
    transaction::state(progress) == OperationState::Active
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_named_is_refused_and_a_tier_is_kept() {
        assert!(chosen(None, None).is_err());
        assert_eq!(
            chosen(Some("vimbai.book.company"), None).unwrap(),
            Chosen::Profile(BookTypeId::Company)
        );
        assert_eq!(
            chosen(None, Some("business")).unwrap(),
            Chosen::LegacyTier("business".into())
        );
        assert!(chosen(None, Some("empire")).is_err());
        assert_eq!(operation_id(Some("op-1")).unwrap(), "op-1");
        assert!(!ready(Progress {
            book_durable: true,
            owner_durable: false
        }));
        assert!(ready(Progress {
            book_durable: true,
            owner_durable: true
        }));
    }
}
