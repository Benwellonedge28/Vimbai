//! An owned external identifier checked once at the authority boundary.

use super::{errors::SecurityError, validation::identifier};

#[derive(Clone, Eq, PartialEq)]
pub(crate) struct Identifier(String);

impl Identifier {
    pub(crate) fn parse(value: String) -> Result<Self, SecurityError> {
        identifier(&value)?;
        Ok(Self(value))
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}
