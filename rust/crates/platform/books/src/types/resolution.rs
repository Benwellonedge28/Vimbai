//! Which profile a request means: an exact profile id at an edition the engine supports. What the person pays for is not
//! asked; a plan never picks a Book's type.

use super::definition;
use crate::errors::BookError;
use crate::foundation::book_type::{BookTypeId, Classification};

/// Resolve a requested profile and edition. An edition newer than the definition is refused; an older one stays as
/// asked, so a Book opened on it reads the same.
pub fn resolve(id: &str, edition: Option<u32>) -> Result<Classification, BookError> {
    let profile = BookTypeId::parse(id)?;
    let current = definition::of(profile).edition;
    let edition = edition.unwrap_or(current);
    if edition == 0 || edition > current {
        return Err(BookError::UnsupportedEdition(format!(
            "{id} has no edition {edition} here; the newest is {current}."
        )));
    }
    Ok(Classification::Resolved { profile, edition })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_exact_profile_resolves_at_its_edition_and_a_future_edition_is_refused() {
        assert_eq!(
            resolve(BookTypeId::SoleTrader.id(), None).unwrap(),
            Classification::Resolved {
                profile: BookTypeId::SoleTrader,
                edition: 1
            }
        );
        assert!(matches!(
            resolve(BookTypeId::SoleTrader.id(), Some(9)),
            Err(BookError::UnsupportedEdition(_))
        ));
        assert!(matches!(
            resolve("premium", None),
            Err(BookError::ProfileUnknown(_))
        ));
    }
}
