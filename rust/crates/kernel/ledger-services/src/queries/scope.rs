//! A query is for one Book, checked when it starts and again when it resumes.

use crate::foundation::{ServiceError, ServiceScope};

pub fn check(scope: &ServiceScope, book: &str) -> Result<(), ServiceError> {
    if scope.book.as_str() == book {
        Ok(())
    } else {
        Err(ServiceError::OutOfScope)
    }
}
