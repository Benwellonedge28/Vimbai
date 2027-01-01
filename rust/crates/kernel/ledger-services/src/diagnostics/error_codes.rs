//! A stable code for each kind of service error. Whether to retry comes from the kind, never from the words.

use crate::foundation::ServiceError;

pub fn code(error: &ServiceError) -> &'static str {
    error.category()
}

pub fn may_retry(error: &ServiceError) -> bool {
    error.may_retry()
}
