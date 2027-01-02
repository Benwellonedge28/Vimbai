//! Everything compared is of the caller's Book; a subsidiary ledger of another Book is refused, and withheld members never raise the
//! confidence of a comparison.

use crate::foundation::{ServiceError, ServiceScope};
use crate::subsidiary_ledgers::reader::Subledger;

pub fn within(scope: &ServiceScope, subledger: &Subledger) -> Result<(), ServiceError> {
    if subledger.reference.book == scope.book.as_str() {
        Ok(())
    } else {
        Err(ServiceError::OutOfScope)
    }
}
