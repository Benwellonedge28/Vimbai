//! Compare the stored staging state before allowing an isolated publication.

use vimbai_store::{dump::Dump, StoreError};

use super::failure_model::RecoveryFailure;

pub(crate) fn require_intact_readback(expected: &Dump, actual: &Dump) -> Result<(), StoreError> {
    if expected.records.len() != actual.records.len()
        || expected.edges.len() != actual.edges.len()
        || !expected.differences(actual).is_empty()
    {
        return Err(RecoveryFailure::ReadbackMismatch.error());
    }
    Ok(())
}
