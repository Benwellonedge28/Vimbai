//! Bound evidence disclosure using trusted record and request times.

use serde_json::Value;
use std::num::NonZeroU64;
use vimbai_store::StoreError;

pub(super) fn require_visible(
    row: &Value,
    now: u64,
    maximum_age: Option<NonZeroU64>,
) -> Result<u64, StoreError> {
    let recorded = row["recorded_at_unix_seconds"]
        .as_u64()
        .filter(|time| *time > 0)
        .ok_or_else(super::context_digest::damaged)?;
    let age = now
        .checked_sub(recorded)
        .ok_or_else(super::context_digest::damaged)?;
    if maximum_age.is_some_and(|limit| age > limit.get()) {
        return Err(StoreError::NotFound);
    }
    Ok(recorded)
}
