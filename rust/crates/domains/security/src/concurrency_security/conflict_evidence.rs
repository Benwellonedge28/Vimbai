//! Stable diagnostics for unavailable or inconsistent native commit evidence.

use vimbai_store::StoreError;

pub(super) fn missing_commit() -> StoreError {
    StoreError::Conflict("security.commit.evidence_missing".into())
}

pub(super) fn changed_commit() -> StoreError {
    StoreError::Conflict("security.commit.evidence_mismatch".into())
}
