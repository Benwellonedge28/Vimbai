//! A control account by the Book it belongs to and its account number, never by the old category word alone.

use crate::foundation::ServiceError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ControlRef {
    pub book: String,
    pub account: String,
}

impl ControlRef {
    pub fn new(book: &str, account: &str) -> Result<Self, ServiceError> {
        if book.trim().is_empty() || account.trim().is_empty() {
            return Err(ServiceError::InvalidReference(
                "a control account needs its Book and its account number".into(),
            ));
        }
        Ok(Self {
            book: book.to_owned(),
            account: account.to_owned(),
        })
    }
}
