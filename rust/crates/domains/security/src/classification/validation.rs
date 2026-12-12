//! Validate stored classification identifiers consistently.

use vimbai_store::{read::refused, StoreError};

pub(super) fn identifier(value: &str) -> Result<(), StoreError> {
    crate::foundation::validation::identifier(value)
        .map_err(|_| refused("invalid security classification identifier"))
}

pub(super) fn unknown() -> StoreError {
    refused("unknown security classification")
}
