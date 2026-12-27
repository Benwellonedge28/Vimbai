//! The document or list that says so.

use std::fmt;

use crate::CurrencyError;

/// What a person can look up: a law, a central bank's notice, a published list.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SourceReference(String);

impl SourceReference {
    pub fn new(text: &str) -> Result<Self, CurrencyError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(CurrencyError::InvalidDefinition("a source".into()));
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
