//! Every entry a read returns is of the caller's Book. One that is not is not returned, and the read says it met one.

use crate::foundation::{ServiceError, ServiceScope};
use crate::journal_read::journal_reader::JournalRecord;

pub fn only_this_book(scope: &ServiceScope, entries: &[JournalRecord]) -> Result<(), ServiceError> {
    if entries
        .iter()
        .all(|entry| entry.reference.book == scope.book.as_str())
    {
        Ok(())
    } else {
        Err(ServiceError::OutOfScope)
    }
}
