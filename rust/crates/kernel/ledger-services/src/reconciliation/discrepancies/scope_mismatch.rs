//! A row from another Book. It is refused, and what it is stays unsaid.

use crate::foundation::ServiceError;

pub fn refuse(row_book: &str, asked_book: &str) -> Result<(), ServiceError> {
    if row_book == asked_book {
        Ok(())
    } else {
        Err(ServiceError::OutOfScope)
    }
}
