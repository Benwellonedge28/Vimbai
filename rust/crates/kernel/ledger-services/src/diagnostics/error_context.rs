//! An error's context: its code and a correlation id. No credentials, and nothing from outside the caller's Book.

use crate::foundation::ServiceError;

pub fn context(error: &ServiceError, correlation: &str) -> (String, String) {
    (error.category().to_owned(), correlation.to_owned())
}
