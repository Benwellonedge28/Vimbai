//! Book authority and request scope resolved at the tenancy boundary.

use vimbai_store::BookScope;

use crate::foundation::{errors::SecurityError, validation::identifier};

use super::organisation::Organisation;

#[derive(Clone)]
pub struct Book {
    scope: BookScope,
    organisation: Organisation,
}

impl Book {
    /// Bind storage to the same Book that tenancy actually resolved.
    pub fn from_tenancy(
        scope: BookScope,
        resolved_book: &str,
        organisation: Organisation,
    ) -> Result<Self, SecurityError> {
        identifier(&scope.book_id)?;
        if scope.book_id != resolved_book {
            return Err(SecurityError::ScopeMismatch);
        }
        Ok(Self {
            scope,
            organisation,
        })
    }

    pub fn scope(&self) -> &BookScope {
        &self.scope
    }

    pub fn organisation(&self) -> &Organisation {
        &self.organisation
    }
}
