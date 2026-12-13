//! Translate typed security refusals at the storage boundary.

use vimbai_store::StoreError;

use super::errors::SecurityError;

pub(crate) fn forbidden(error: SecurityError) -> StoreError {
    StoreError::Forbidden(error.code().into())
}

pub(crate) fn invalid(error: SecurityError) -> StoreError {
    StoreError::Invalid(error.code().into())
}
