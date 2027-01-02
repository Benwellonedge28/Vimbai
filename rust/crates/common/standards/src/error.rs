//! What can go wrong with a standard.

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StandardsError {
    /// Words that are not an identity, a label or a date, with what they were meant to be.
    Unreadable { what: &'static str, said: String },
    /// A record that cannot be true, with why.
    Definition(String),
    /// Two records that cannot both be in one register, with why.
    Conflict(String),
    /// Nothing with this identity is held.
    Unknown(String),
    /// More than one thing answers, with each; none is chosen.
    Ambiguous {
        asked: String,
        candidates: Vec<String>,
    },
    /// No edition of the standard applies on the day asked, with why.
    NotApplicable(String),
}

impl StandardsError {
    /// A word for programs. It never changes.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Unreadable { .. } => "standards.unreadable",
            Self::Definition(_) => "standards.definition",
            Self::Conflict(_) => "standards.conflict",
            Self::Unknown(_) => "standards.unknown",
            Self::Ambiguous { .. } => "standards.ambiguous",
            Self::NotApplicable(_) => "standards.not_applicable",
        }
    }
}

impl fmt::Display for StandardsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable { what, said } => write!(f, "{said:?} is not {what}"),
            Self::Definition(why) | Self::Conflict(why) | Self::NotApplicable(why) => {
                write!(f, "{why}")
            }
            Self::Unknown(what) => write!(f, "no standard, edition or body {what} is held"),
            Self::Ambiguous { asked, candidates } => {
                write!(f, "{asked} could be {}; say which", candidates.join(" or "))
            }
        }
    }
}

impl std::error::Error for StandardsError {}
