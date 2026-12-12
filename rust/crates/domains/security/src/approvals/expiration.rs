//! Server-calculated approval windows and expiry checks.

use vimbai_common::clock::unix_seconds;
use vimbai_store::{check_revision_deadline, StoreError};
use serde_json::Value;

/// Repository default for a proposal window. Deployments may configure a different duration.
pub const DEFAULT_LIFETIME_SECONDS: u64 = 3600;
pub(super) fn deadline(lifetime_seconds: u64) -> Result<u64, StoreError> {
    let now = unix_seconds().ok_or_else(|| StoreError::Graph("system clock unavailable".into()))?;
    now.checked_add(lifetime_seconds)
        .filter(|deadline| *deadline > now)
        .ok_or_else(|| StoreError::Graph("invalid approval lifetime".into()))
}

pub(super) fn require_current(proposal: &Value) -> Result<u64, StoreError> {
    let expires_at = proposal["expires_at"].as_u64().ok_or_else(|| {
        StoreError::Conflict("proposal has no approval deadline and needs replacement".into())
    })?;
    check_revision_deadline(Some(expires_at))?;
    Ok(expires_at)
}
