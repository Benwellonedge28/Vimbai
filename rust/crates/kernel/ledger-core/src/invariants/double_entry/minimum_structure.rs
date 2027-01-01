//! An entry has a day and at least two lines.

use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;

pub fn check(entry: &Entry) -> Result<(), LedgerError> {
    if entry.effective.is_none() {
        return Err(LedgerError::NoDay);
    }
    if entry.lines.len() < 2 {
        return Err(LedgerError::TooFewLines);
    }
    Ok(())
}
