//! Canonical validation of an operation key supplied by an API or local executor.

use vimbai_store::{read::refused, StoreError};

pub fn require_key(value: Option<&str>) -> Result<&str, StoreError> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty() && !value.chars().any(char::is_control))
        .ok_or_else(|| refused("protected manual journal requires an idempotency key"))
}
