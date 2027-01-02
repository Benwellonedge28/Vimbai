//! The names standards, their editions and the bodies that issue them are known by.

mod authority_id;
mod edition_id;
mod standard_id;

pub use authority_id::AuthorityId;
pub use edition_id::EditionId;
pub use standard_id::StandardId;

use crate::StandardsError;

/// A key of lower-case letters, digits and hyphens, as identities here are written.
pub(crate) fn key(text: &str, what: &'static str) -> Result<String, StandardsError> {
    let fits = !text.is_empty()
        && text.len() <= 64
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !text.starts_with('-')
        && !text.ends_with('-');
    if fits {
        Ok(text.to_owned())
    } else {
        Err(StandardsError::Unreadable {
            what,
            said: text.to_owned(),
        })
    }
}
