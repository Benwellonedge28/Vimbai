//! Stable conflict codes for replica diagnostics without record identifiers or amounts.

use vimbai_store::StoreError;

pub(crate) fn sequence() -> StoreError {
    StoreError::Conflict("security.sync.sequence_conflict".into())
}

pub(crate) fn historic_confirmation() -> StoreError {
    StoreError::Conflict("security.sync.historic_confirmation_mismatch".into())
}

pub(crate) fn checkpoint() -> StoreError {
    StoreError::Conflict("security.sync.checkpoint_invalid".into())
}
