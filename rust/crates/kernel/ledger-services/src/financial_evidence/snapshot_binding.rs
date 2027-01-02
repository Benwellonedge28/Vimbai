//! Evidence tied to the cut it was read at. Two pieces read at different cuts are not compared.

use crate::foundation::ServiceError;

pub fn same_cut(one: u64, two: u64) -> Result<u64, ServiceError> {
    if one == two {
        Ok(one)
    } else {
        Err(ServiceError::IncompatibleCut)
    }
}
