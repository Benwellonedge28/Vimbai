//! Moving a profile to a new edition. Books opened on an older edition keep reading as they did: their edition is on
//! their record, and the registry keeps every edition it ever had.

use super::registration::Registry;
use crate::errors::BookError;
use crate::foundation::book_type::{BookTypeId, Classification};

/// Register a newer edition of a profile, approved by someone, leaving every Book on its own edition.
pub fn publish(
    registry: &mut Registry,
    profile: BookTypeId,
    edition: u32,
    approved_by: &str,
) -> Result<(), BookError> {
    if approved_by.trim().is_empty() {
        return Err(BookError::IncompleteEvidence(
            "A new edition names who approved it.".into(),
        ));
    }
    registry.register(profile, edition)
}

/// Whether a Book's recorded classification can still be reproduced here.
pub fn reproducible(registry: &Registry, classification: &Classification) -> bool {
    match classification {
        Classification::Resolved { profile, edition } => registry.has_edition(*profile, *edition),
        Classification::Unresolved { .. } => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_edition_leaves_a_book_on_the_old_one_reproducible() {
        let mut registry = Registry::launch();
        let old = Classification::Resolved {
            profile: BookTypeId::Household,
            edition: 1,
        };
        assert!(publish(&mut registry, BookTypeId::Household, 2, "").is_err());
        publish(&mut registry, BookTypeId::Household, 2, "Samuel").unwrap();
        assert!(reproducible(&registry, &old));
        assert!(!reproducible(
            &registry,
            &Classification::Resolved {
                profile: BookTypeId::Household,
                edition: 3
            }
        ));
    }
}
