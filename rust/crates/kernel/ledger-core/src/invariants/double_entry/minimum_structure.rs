//! An entry has at least two lines.

use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;

pub fn check(entry: &Entry) -> Result<(), LedgerError> {
    if entry.lines.len() < 2 {
        return Err(LedgerError::TooFewLines);
    }
    Ok(())
}
