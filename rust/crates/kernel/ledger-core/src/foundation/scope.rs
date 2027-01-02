//! Whose ledger a record belongs to: a Book, and its organisation where there is one.

use crate::foundation::errors::LedgerError;
use crate::foundation::identifiers::{BookId, OrganisationId};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LedgerScope {
    pub book: BookId,
    pub organisation: Option<OrganisationId>,
}

impl LedgerScope {
    pub fn book(book: BookId) -> Self {
        Self {
            book,
            organisation: None,
        }
    }

    /// A record of another scope is refused, whatever else it shares with this one.
    pub fn require(&self, found: &LedgerScope) -> Result<(), LedgerError> {
        if self == found {
            return Ok(());
        }
        Err(LedgerError::ScopeMismatch {
            expected: self.book.to_string(),
            found: found.book.to_string(),
        })
    }
}
