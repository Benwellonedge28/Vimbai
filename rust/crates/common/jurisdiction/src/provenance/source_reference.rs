//! The document or list that says so.

use std::fmt;

use crate::JurisdictionError;

/// What a person can look up: a law, a treaty, a published list, or a business's own note for a place it keeps for itself.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceReference(String);

impl SourceReference {
    pub fn new(text: &str) -> Result<Self, JurisdictionError> {
        let text = text.trim();
        if text.is_empty() || text.len() > 512 || text.chars().any(char::is_control) {
            return Err(JurisdictionError::unreadable("a source", text));
        }
        Ok(Self(text.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SourceReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
