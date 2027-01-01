//! A rebuild writes a new generation beside the old, checks it, and only then makes it current. A rebuild that stops leaves the old one
//! current.

use crate::foundation::ServiceError;

pub fn swap(current: u64, built: u64, verified: bool) -> Result<u64, ServiceError> {
    if built <= current {
        return Err(ServiceError::Refused(
            "a rebuild makes a newer generation".into(),
        ));
    }
    if !verified {
        return Err(ServiceError::Refused(
            "the rebuilt figures were not checked against the journal".into(),
        ));
    }
    Ok(built)
}
