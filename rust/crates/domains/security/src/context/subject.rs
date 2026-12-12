//! Principal whose permissions are evaluated, independent of the acting principal.

use crate::foundation::{errors::SecurityError, validation::identifier};

use super::actor::Actor;

#[derive(Clone, Eq, PartialEq)]
pub struct Subject(String);

impl Subject {
    pub fn same_as_actor(actor: &Actor) -> Self {
        Self(actor.id().to_owned())
    }

    /// Only use an identity supplied by the authority that resolved the subject.
    pub fn from_identity(id: String) -> Result<Self, SecurityError> {
        identifier(&id)?;
        Ok(Self(id))
    }

    pub fn id(&self) -> &str {
        &self.0
    }
}
