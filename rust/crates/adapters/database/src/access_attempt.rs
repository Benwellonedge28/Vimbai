//! Keep the existing simulation journal append-only through native record APIs.

use serde_json::Value;

use crate::{RecordKind, StoreError, ACCESS_ATTEMPT};

pub(crate) fn reject_mutation(kind: RecordKind) -> Result<(), StoreError> {
    if kind == ACCESS_ATTEMPT {
        return Err(StoreError::Forbidden(
            "security.evidence.attempt_is_append_only".into(),
        ));
    }
    Ok(())
}

/// A logical restore may add evidence or repeat an exact import.
pub(crate) fn require_restore_match(
    existing: Option<&Value>,
    incoming: &Value,
) -> Result<bool, StoreError> {
    match existing {
        None => Ok(true),
        Some(current) if current == incoming => Ok(false),
        Some(_) => Err(StoreError::Conflict(
            "security.evidence.attempt_restore_conflict".into(),
        )),
    }
}
