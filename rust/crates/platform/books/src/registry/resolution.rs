//! Resolving the type of a Book being opened: an explicit profile at an exact edition, or a legacy tier kept unresolved.
//! A tier becomes a profile only through an approved mapping, never here.

use super::registration::Registry;
use crate::errors::BookError;
use crate::foundation::book_type::Classification;
use crate::types::compatibility::LEGACY_TIERS;

/// The classification a new Book gets from what its request said.
pub fn for_new_book(
    registry: &Registry,
    book_type: Option<&str>,
    edition: Option<u32>,
    tier: Option<&str>,
) -> Result<Classification, BookError> {
    match (
        book_type.filter(|one| !one.trim().is_empty()),
        tier.filter(|one| !one.trim().is_empty()),
    ) {
        (Some(id), _) => {
            let resolved = crate::types::resolution::resolve(id, edition)?;
            if let Classification::Resolved { profile, edition } = &resolved {
                if !registry.has_edition(*profile, *edition) {
                    return Err(BookError::UnsupportedEdition(format!(
                        "{profile} edition {edition} is not registered here."
                    )));
                }
            }
            Ok(resolved)
        }
        (None, Some(tier)) if LEGACY_TIERS.contains(&tier) => Ok(Classification::Unresolved {
            legacy_tier: Some(tier.to_owned()),
        }),
        (None, Some(tier)) => Err(BookError::ProfileUnknown(format!(
            "tier must be one of {LEGACY_TIERS:?}, or name a Book type; {tier} is neither."
        ))),
        (None, None) => Err(BookError::InvalidDescriptor(
            "Say what kind of Book this is: a Book type, or a tier from an older app.".into(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::book_type::BookTypeId;

    #[test]
    fn a_profile_resolves_a_tier_stays_a_tier_and_nothing_is_not_personal() {
        let registry = Registry::launch();
        assert_eq!(
            for_new_book(
                &registry,
                Some(BookTypeId::Company.id()),
                None,
                Some("business")
            )
            .unwrap(),
            Classification::Resolved {
                profile: BookTypeId::Company,
                edition: 1
            }
        );
        assert_eq!(
            for_new_book(&registry, None, None, Some("business")).unwrap(),
            Classification::Unresolved {
                legacy_tier: Some("business".into())
            }
        );
        assert!(for_new_book(&registry, None, None, None).is_err());
        assert!(for_new_book(&registry, None, None, Some("charity")).is_err());
    }
}
