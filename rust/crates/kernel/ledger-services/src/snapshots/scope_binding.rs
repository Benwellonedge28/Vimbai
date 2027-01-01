//! A snapshot is of one Book, checked before anything in it is read.

use crate::foundation::{ServiceError, ServiceScope};

pub fn bind(scope: &ServiceScope, book: &str) -> Result<(), ServiceError> {
    if scope.book.as_str() == book {
        Ok(())
    } else {
        Err(ServiceError::OutOfScope)
    }
}
