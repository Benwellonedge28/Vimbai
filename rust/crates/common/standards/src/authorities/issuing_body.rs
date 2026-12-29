//! A body that issues standards, by its own name.

use crate::identity::AuthorityId;
use crate::StandardsError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IssuingBody {
    pub id: AuthorityId,
    pub name: String,
}

impl IssuingBody {
    pub fn new(id: AuthorityId, name: &str) -> Result<Self, StandardsError> {
        if name.trim().is_empty() {
            return Err(StandardsError::Definition(format!(
                "the body {id} has no name"
            )));
        }
        Ok(Self {
            id,
            name: name.trim().to_owned(),
        })
    }
}
