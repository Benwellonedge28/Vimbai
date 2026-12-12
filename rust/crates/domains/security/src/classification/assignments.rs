//! Bind a validated clearance assignment to a subject and Book.

use vimbai_store::{read::refused, StoreError};

use super::{clearance::Clearance, validation::identifier};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Assignment {
    book_id: String,
    subject_id: String,
    clearance: Clearance,
}

impl Assignment {
    pub fn new(
        book_id: String,
        subject_id: String,
        clearance: Clearance,
    ) -> Result<Self, StoreError> {
        identifier(&book_id)?;
        identifier(&subject_id)?;
        Ok(Self {
            book_id,
            subject_id,
            clearance,
        })
    }

    pub fn for_subject(&self, book_id: &str, subject_id: &str) -> Result<&Clearance, StoreError> {
        if self.book_id != book_id || self.subject_id != subject_id {
            return Err(refused(
                "classification assignment is outside the requested scope",
            ));
        }
        Ok(&self.clearance)
    }
}
