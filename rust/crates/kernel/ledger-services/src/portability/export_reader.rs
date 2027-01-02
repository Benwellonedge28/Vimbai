//! An export reads one Book at one cut; a read that finds the cut gone stops.

use crate::foundation::ServiceError;

pub fn at(expected: u64, found: u64) -> Result<u64, ServiceError> {
    if expected == found {
        Ok(found)
    } else {
        Err(ServiceError::IncompatibleCut)
    }
}
