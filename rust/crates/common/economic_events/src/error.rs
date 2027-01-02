//! What can go wrong with an economic event.

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventError {
    /// Words that are not an identity, a kind, an amount or a time, with what they were meant to be.
    Unreadable { what: &'static str, said: String },
    /// An event that cannot be true as described, with why.
    Definition(String),
    /// Two events, or an event and what it points at, belong to different Books.
    ScopeMismatch(String),
    /// Two different events under one identity. Both are kept; neither is chosen.
    Conflict(String),
    /// A figure that cannot be given without something more, such as a valuation, with what is missing.
    NotDetermined(String),
}

impl EventError {
    /// A word for programs. It never changes.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Unreadable { .. } => "economic_events.unreadable",
            Self::Definition(_) => "economic_events.definition",
            Self::ScopeMismatch(_) => "economic_events.scope_mismatch",
            Self::Conflict(_) => "economic_events.conflict",
            Self::NotDetermined(_) => "economic_events.not_determined",
        }
    }
}

impl fmt::Display for EventError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable { what, said } => write!(f, "{said:?} is not {what}"),
            Self::Definition(why)
            | Self::ScopeMismatch(why)
            | Self::Conflict(why)
            | Self::NotDetermined(why) => write!(f, "{why}"),
        }
    }
}

impl std::error::Error for EventError {}
