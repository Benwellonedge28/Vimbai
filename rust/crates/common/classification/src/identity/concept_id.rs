//! The identity of a category inside a scheme.

use std::fmt;

use crate::ClassificationError;

/// A key that names one category for every edition of its scheme, so a category whose code or label changes is still the same one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConceptId(String);

impl ConceptId {
    pub fn new(text: &str) -> Result<Self, ClassificationError> {
        super::key(text.trim(), "the identity of a category").map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ConceptId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
