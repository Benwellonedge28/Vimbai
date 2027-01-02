//! What can go wrong with a classification.

use std::fmt;

use vimbai_common::errors::ResourceError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClassificationError {
    /// Words that are not a code, an identity or a label, with what they were meant to be.
    Unreadable { what: &'static str, said: String },
    /// A record that cannot be true, with why.
    Definition(String),
    /// Two records that cannot both be in one register, with why.
    Conflict(String),
    /// Categories that would be broader than themselves, in the order found.
    Cycle(Vec<String>),
    /// Nothing has this identity in the register asked.
    Unknown(String),
    /// The scheme or edition asked for is not here. This is not the same as finding nothing.
    EditionUnavailable(String),
    /// The scheme's own source has not been checked, so its categories cannot be relied on.
    Unverified(String),
    /// The work was stopped before it finished.
    Resource(ResourceError),
}

impl ClassificationError {
    /// A word for programs. It never changes.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Unreadable { .. } => "classification.unreadable",
            Self::Definition(_) => "classification.definition",
            Self::Conflict(_) => "classification.conflict",
            Self::Cycle(_) => "classification.cycle",
            Self::Unknown(_) => "classification.unknown",
            Self::EditionUnavailable(_) => "classification.edition_unavailable",
            Self::Unverified(_) => "classification.unverified",
            Self::Resource(_) => "classification.resource",
        }
    }

    pub(crate) fn unreadable(what: &'static str, said: &str) -> Self {
        Self::Unreadable {
            what,
            said: said.to_owned(),
        }
    }
}

impl fmt::Display for ClassificationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable { what, said } => write!(f, "{said:?} is not {what}"),
            Self::Definition(why) | Self::Conflict(why) | Self::Unverified(why) => f.write_str(why),
            Self::Cycle(found) => write!(
                f,
                "these categories would be broader than themselves: {}",
                found.join(", ")
            ),
            Self::Unknown(what) => write!(f, "there is no {what} in this register"),
            Self::EditionUnavailable(what) => write!(f, "{what} is not in this register"),
            Self::Resource(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for ClassificationError {}

impl From<ResourceError> for ClassificationError {
    fn from(error: ResourceError) -> Self {
        Self::Resource(error)
    }
}
