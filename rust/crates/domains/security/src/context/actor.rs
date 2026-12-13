//! Identity of the actor who initiated an operation.

use crate::foundation::{errors::SecurityError, identifiers::Identifier};

#[derive(Clone, Eq, PartialEq)]
pub struct Actor(Identifier);

impl Actor {
    pub fn from_identity(id: String) -> Result<Self, SecurityError> {
        Ok(Self(Identifier::parse(id)?))
    }

    pub fn id(&self) -> &str {
        self.0.as_str()
    }
}
