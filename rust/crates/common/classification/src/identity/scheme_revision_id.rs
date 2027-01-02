//! One edition of a scheme.

use std::fmt;

use super::SchemeId;
use crate::ClassificationError;

/// A scheme and the name of its edition, such as `un/isic` `rev4`. An edition is never changed; a change is a new edition.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SchemeRevisionId {
    scheme: SchemeId,
    edition: String,
}

impl SchemeRevisionId {
    pub fn new(scheme: SchemeId, edition: &str) -> Result<Self, ClassificationError> {
        let edition = edition.trim();
        if edition.is_empty()
            || edition.len() > 64
            || edition.chars().any(|c| c.is_control() || c == '@')
        {
            return Err(ClassificationError::unreadable(
                "the edition of a scheme",
                edition,
            ));
        }
        Ok(Self {
            scheme,
            edition: edition.to_owned(),
        })
    }

    pub fn scheme(&self) -> &SchemeId {
        &self.scheme
    }

    pub fn edition(&self) -> &str {
        &self.edition
    }
}

impl fmt::Display for SchemeRevisionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}@{}", self.scheme, self.edition)
    }
}
