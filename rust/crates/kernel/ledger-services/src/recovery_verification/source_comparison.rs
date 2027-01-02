//! The source and the copy read at the same intended cut; copies at another cut are not compared.

use crate::foundation::ServiceError;

pub fn same_cut(source: u64, restored: u64) -> Result<(), ServiceError> {
    if source == restored {
        Ok(())
    } else {
        Err(ServiceError::IncompatibleCut)
    }
}
