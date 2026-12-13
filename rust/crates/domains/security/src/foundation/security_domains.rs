//! Security domain of a Book and its current owning authority.

use vimbai_store::{read::refused, StoreError};

use crate::context::builder::SecurityContext;

use super::{invariants, validation::identifier};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KeyDomain {
    book: String,
    organisation: Option<String>,
}

impl KeyDomain {
    pub fn new(book: String, organisation: Option<String>) -> Result<Self, StoreError> {
        let invalid = |_| refused("invalid security key domain");
        identifier(&book).map_err(invalid)?;
        if let Some(organisation) = &organisation {
            identifier(organisation).map_err(invalid)?;
        }
        Ok(Self { book, organisation })
    }

    pub fn book_id(&self) -> &str {
        &self.book
    }

    pub fn organisation_id(&self) -> Option<&str> {
        self.organisation.as_deref()
    }

    pub fn require_context(&self, context: &SecurityContext) -> Result<(), StoreError> {
        invariants::require_scope(
            (&self.book, self.organisation.as_deref()),
            (&context.scope().book_id, context.organisation().id()),
        )
        .map_err(|_| {
            StoreError::Forbidden("verification key is outside the admitted security domain".into())
        })
    }
}
