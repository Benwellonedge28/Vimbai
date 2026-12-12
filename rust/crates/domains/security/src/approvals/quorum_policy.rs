//! Validation of the number of distinct required reviewers.

use serde_json::Value;
use vimbai_store::{read::refused, StoreError};

pub(crate) fn quorum(record: &Value, key: &str, default: usize) -> Result<usize, StoreError> {
    match record.get(key) {
        None => Ok(default),
        Some(value) => value
            .as_u64()
            .and_then(|count| usize::try_from(count).ok())
            .filter(|count| *count != 0)
            .ok_or_else(|| refused("approval quorum must be a positive whole number")),
    }
}
