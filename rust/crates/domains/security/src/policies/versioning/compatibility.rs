//! Enforce the signed predecessor contract for revision comparison and activation.

use vimbai_store::StoreError;

pub(in crate::policies) fn require_predecessor(
    current: Option<&str>,
    declared: Option<&str>,
) -> Result<(), StoreError> {
    if current != declared {
        return Err(revision_changed());
    }
    Ok(())
}

pub(in crate::policies) fn revision_changed() -> StoreError {
    StoreError::Conflict("expected authority revision is not current".into())
}
