//! What can go wrong with the terms of an agreement.

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContractError {
    /// Words that are not an identity, an amount or a day, with what they were meant to be.
    Unreadable { what: &'static str, said: String },
    /// Terms that cannot be true, with why.
    Definition(String),
    /// Two revisions or records that cannot both stand, with why. Neither is chosen.
    Conflict(String),
    /// No revision of the terms is known for the day asked.
    NotInEffect(String),
}

impl ContractError {
    /// A word for programs. It never changes.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Unreadable { .. } => "contracts.unreadable",
            Self::Definition(_) => "contracts.definition",
            Self::Conflict(_) => "contracts.conflict",
            Self::NotInEffect(_) => "contracts.not_in_effect",
        }
    }
}

impl fmt::Display for ContractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable { what, said } => write!(f, "{said:?} is not {what}"),
            Self::Definition(why) | Self::Conflict(why) | Self::NotInEffect(why) => {
                write!(f, "{why}")
            }
        }
    }
}

impl std::error::Error for ContractError {}
