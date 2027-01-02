//! What a run may look at: one Book, all or some of its accounts, and the days compared. It is fixed before any evidence is read.

use crate::foundation::ServiceError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckScope {
    pub book: String,
    pub accounts: Option<Vec<String>>,
    pub from: Option<String>,
    pub until: Option<String>,
}

impl CheckScope {
    pub fn whole(book: &str) -> Self {
        Self {
            book: book.to_owned(),
            accounts: None,
            from: None,
            until: None,
        }
    }

    pub fn holds(&self, book: &str) -> Result<(), ServiceError> {
        if self.book == book {
            Ok(())
        } else {
            Err(ServiceError::OutOfScope)
        }
    }

    pub fn whole_book(&self) -> bool {
        self.accounts.is_none()
    }
}
