//! A participant, by the reference its owner keeps, and its role in the event.

use crate::EventError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ParticipantRole {
    /// The Book whose event it is.
    ReportingEntity,
    Counterparty,
    Intermediary,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Participant {
    pub role: ParticipantRole,
    pub reference: String,
}

impl Participant {
    pub fn new(role: ParticipantRole, reference: &str) -> Result<Self, EventError> {
        if reference.trim().is_empty() {
            return Err(EventError::Definition(format!("a {role:?} must be named")));
        }
        Ok(Self {
            role,
            reference: reference.trim().to_owned(),
        })
    }
}
