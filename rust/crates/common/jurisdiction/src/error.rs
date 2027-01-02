//! What can go wrong with a place.

use std::fmt;

use vimbai_common::errors::ResourceError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JurisdictionError {
    /// Words that are not a name, a code or an identity of a place, with what they were meant to be.
    Unreadable { what: &'static str, said: String },
    /// A record that cannot be true, with why.
    Definition(String),
    /// Two records that cannot both be in one register, with why.
    Conflict(String),
    /// Places that would hold each other, in the order found.
    Cycle(Vec<String>),
    /// No place has this identity in the register asked.
    Unknown(String),
    /// The register or the edition of a list of codes was asked for and is not here. This is not the same as finding nothing.
    EditionUnavailable(String),
    /// What a question needs and was not given, such as where a business is incorporated.
    MissingContext(String),
    /// The work was stopped before it finished.
    Resource(ResourceError),
}

impl JurisdictionError {
    /// A word for programs. It never changes.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Unreadable { .. } => "jurisdiction.unreadable",
            Self::Definition(_) => "jurisdiction.definition",
            Self::Conflict(_) => "jurisdiction.conflict",
            Self::Cycle(_) => "jurisdiction.cycle",
            Self::Unknown(_) => "jurisdiction.unknown",
            Self::EditionUnavailable(_) => "jurisdiction.edition_unavailable",
            Self::MissingContext(_) => "jurisdiction.missing_context",
            Self::Resource(_) => "jurisdiction.resource",
        }
    }

    pub(crate) fn unreadable(what: &'static str, said: &str) -> Self {
        Self::Unreadable {
            what,
            said: said.to_owned(),
        }
    }
}

impl fmt::Display for JurisdictionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable { what, said } => write!(f, "{said:?} is not {what}"),
            Self::Definition(why) | Self::Conflict(why) => f.write_str(why),
            Self::Cycle(places) => write!(
                f,
                "these places would hold each other: {}",
                places.join(", ")
            ),
            Self::Unknown(what) => write!(f, "there is no place {what} in this register"),
            Self::EditionUnavailable(what) => write!(f, "{what} is not in this register"),
            Self::MissingContext(what) => write!(f, "{what} was not given"),
            Self::Resource(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for JurisdictionError {}

impl From<ResourceError> for JurisdictionError {
    fn from(error: ResourceError) -> Self {
        Self::Resource(error)
    }
}
