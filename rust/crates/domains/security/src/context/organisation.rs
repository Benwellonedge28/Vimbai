//! Distinguish organisation-owned Books from independent Books.

use crate::foundation::{errors::SecurityError, validation::identifier};

#[derive(Clone, Eq, PartialEq)]
pub struct Organisation(Option<String>);

impl Organisation {
    pub fn from_tenancy(id: Option<String>) -> Result<Self, SecurityError> {
        if let Some(id) = &id {
            identifier(id)?;
        }
        Ok(Self(id))
    }

    pub fn id(&self) -> Option<&str> {
        self.0.as_deref()
    }
}
