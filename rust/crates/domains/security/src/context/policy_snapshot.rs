//! Identity of a complete policy snapshot to be compared at evaluation and use.

use crate::foundation::{errors::SecurityError, invariants, validation::identifier};

#[derive(Clone, Eq, PartialEq)]
pub struct PolicySnapshot {
    book_id: String,
    revision: String,
}

impl PolicySnapshot {
    /// The policy authority must supply a revision that covers the entire applicable set.
    pub fn from_authority(book_id: String, revision: String) -> Result<Self, SecurityError> {
        identifier(&book_id)?;
        identifier(&revision)?;
        Ok(Self { book_id, revision })
    }

    pub fn require_book(&self, book_id: &str) -> Result<(), SecurityError> {
        invariants::require_book(&self.book_id, book_id)
    }

    pub fn require_same(&self, current: &Self) -> Result<(), SecurityError> {
        self.require_book(&current.book_id)?;
        if self.revision != current.revision {
            return Err(SecurityError::PolicySnapshotChanged);
        }
        Ok(())
    }
}
