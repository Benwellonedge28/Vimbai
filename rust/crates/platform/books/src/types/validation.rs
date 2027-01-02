//! Checks on a set of profile names before it is used: every id known, and no alias claimed by two profiles.

use std::collections::BTreeMap;

use crate::errors::BookError;
use crate::foundation::book_type::BookTypeId;

/// Check aliases (other names a deployment accepts for a profile). An unknown profile or an alias claimed twice refuses
/// the whole set, so nothing half-valid is used.
pub fn aliases(declared: &[(&str, &str)]) -> Result<BTreeMap<String, BookTypeId>, BookError> {
    let mut seen: BTreeMap<String, BookTypeId> = BTreeMap::new();
    for (alias, id) in declared {
        let profile = BookTypeId::parse(id)?;
        let key = alias.trim().to_lowercase();
        if key.is_empty() {
            return Err(BookError::InvalidDescriptor(
                "An alias has to say something.".into(),
            ));
        }
        if let Some(other) = seen.get(&key) {
            if *other != profile {
                return Err(BookError::LegacyMappingAmbiguous(format!(
                    "{alias} names both {other} and {profile}."
                )));
            }
        }
        seen.insert(key, profile);
    }
    Ok(seen)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_alias_for_two_profiles_or_an_unknown_profile_is_refused() {
        let company = BookTypeId::Company.id();
        let hustle = BookTypeId::Hustle.id();
        assert!(aliases(&[("Ltd", company), ("ltd", company)]).is_ok());
        assert!(matches!(
            aliases(&[("Shop", company), ("shop", hustle)]),
            Err(BookError::LegacyMappingAmbiguous(_))
        ));
        assert!(matches!(
            aliases(&[("Farm", "vimbai.book.farm")]),
            Err(BookError::ProfileUnknown(_))
        ));
    }
}
