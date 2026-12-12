//! A stable resource name bound to its owning Book.

use crate::foundation::{errors::SecurityError, validation::identifier};

#[derive(Clone, Eq, PartialEq)]
pub struct Resource {
    book_id: String,
    resource_id: String,
}

impl Resource {
    pub fn new(book_id: String, resource_id: String) -> Result<Self, SecurityError> {
        identifier(&book_id)?;
        identifier(&resource_id)?;
        Ok(Self {
            book_id,
            resource_id,
        })
    }

    pub fn book_id(&self) -> &str {
        &self.book_id
    }

    pub fn id(&self) -> &str {
        &self.resource_id
    }
}
