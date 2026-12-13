//! Validated operation name selected by the executing route or worker.

use crate::foundation::{errors::SecurityError, identifiers::Identifier};

#[derive(Clone, Eq, PartialEq)]
pub struct Action(Identifier);

impl Action {
    pub fn new(name: String) -> Result<Self, SecurityError> {
        Ok(Self(Identifier::parse(name)?))
    }

    pub fn name(&self) -> &str {
        self.0.as_str()
    }
}
