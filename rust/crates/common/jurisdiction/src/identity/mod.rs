//! Names that never change for places, their revisions and their authorities.

mod authority_id;
mod definition_id;
mod external_identifier;
mod jurisdiction_id;
mod namespace;

pub use authority_id::AuthorityId;
pub use definition_id::JurisdictionDefinitionId;
pub use external_identifier::{CodeScheme, ExternalIdentifier};
pub use jurisdiction_id::JurisdictionId;
pub use namespace::JurisdictionNamespace;

/// A key inside a namespace: lower-case letters, digits and `-`, starting with a letter, at most 64 of them.
pub(crate) fn key(text: &str, what: &'static str) -> Result<String, crate::JurisdictionError> {
    let fits = (1..=64).contains(&text.len())
        && text.starts_with(|c: char| c.is_ascii_lowercase())
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if fits {
        Ok(text.to_owned())
    } else {
        Err(crate::JurisdictionError::unreadable(what, text))
    }
}
