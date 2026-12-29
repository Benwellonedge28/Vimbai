//! Finding a standard by its title.

use crate::definitions::Standard;
use crate::identity::AuthorityId;
use crate::registry::StandardsRegistry;
use crate::StandardsError;

/// The standard with this title, from this body when one is named. Two bodies can use one title, so without a body more than one answer
/// is an error that names each; the first is never chosen.
pub fn find_by_title<'a>(
    registry: &'a StandardsRegistry,
    title: &str,
    issuer: Option<&AuthorityId>,
) -> Result<&'a Standard, StandardsError> {
    let wanted = title.trim().to_lowercase();
    let found: Vec<&Standard> = registry
        .standards()
        .filter(|one| {
            one.title.to_lowercase() == wanted
                && issuer.is_none_or(|body| one.issuer.as_ref() == Some(body))
        })
        .collect();
    match found.as_slice() {
        [] => Err(StandardsError::Unknown(title.to_owned())),
        [one] => Ok(one),
        many => Err(StandardsError::Ambiguous {
            asked: title.to_owned(),
            candidates: many.iter().map(|one| one.id.to_string()).collect(),
        }),
    }
}
