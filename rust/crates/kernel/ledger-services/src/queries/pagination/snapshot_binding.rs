//! A page resumes at the cut its cursor names.

use crate::foundation::ServiceError;
use crate::queries::pagination::cursor::Cursor;

pub fn at_cut(cursor: &Cursor, store_cut: u64) -> Result<(), ServiceError> {
    if cursor.cut == store_cut {
        Ok(())
    } else {
        Err(ServiceError::IncompatibleCut)
    }
}
