//! Names that never change for schemes, their editions and their categories.

mod concept_id;
mod namespace;
mod scheme_id;
mod scheme_revision_id;

pub use concept_id::ConceptId;
pub use namespace::NamespaceId;
pub use scheme_id::SchemeId;
pub use scheme_revision_id::SchemeRevisionId;

/// A key: lower-case letters, digits, `-` and `_`, starting with a letter or digit, at most 64 of them.
pub(crate) fn key(text: &str, what: &'static str) -> Result<String, crate::ClassificationError> {
    let fits = (1..=64).contains(&text.len())
        && text.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_');
    if fits {
        Ok(text.to_owned())
    } else {
        Err(crate::ClassificationError::unreadable(what, text))
    }
}
