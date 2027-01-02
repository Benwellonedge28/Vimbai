//! Rows from one source must all come from one edition of it; a mix is refused even when every row looks right on its own.

use crate::foundation::ServiceError;
use crate::reconciliation::matching::candidate::Row;

pub fn one_edition(rows: &[Row]) -> Result<Option<u64>, ServiceError> {
    let mut editions: Vec<u64> = rows.iter().map(|row| row.edition).collect();
    editions.sort_unstable();
    editions.dedup();
    match editions.as_slice() {
        [] => Ok(None),
        [one] => Ok(Some(*one)),
        _ => Err(ServiceError::IncompatibleCut),
    }
}
