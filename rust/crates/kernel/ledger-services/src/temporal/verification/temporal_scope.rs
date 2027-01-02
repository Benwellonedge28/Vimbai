//! A historical view stays in the caller's Book, checked now, not when the history was made.

use crate::foundation::{ServiceError, ServiceScope};
use crate::journal_read::journal_reader::Journal;
use crate::journal_read::verification::scope::only_this_book;

pub fn within(scope: &ServiceScope, journal: &Journal) -> Result<(), ServiceError> {
    only_this_book(scope, &journal.posted)
}
