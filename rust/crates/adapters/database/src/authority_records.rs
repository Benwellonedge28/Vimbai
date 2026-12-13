//! Protect signed authority storage from ordinary record mutation and replacement.

use serde_json::Value;

use crate::{
    journal_security::security_authority_head_id, read::field, BookScope, RecordKind,
    RevisionWrite, StoreError, SECURITY_AUTHORITY, SECURITY_AUTHORITY_REVISION,
};

pub(crate) fn contains(kind: RecordKind) -> bool {
    matches!(kind, SECURITY_AUTHORITY | SECURITY_AUTHORITY_REVISION)
}

pub(crate) fn reject_mutation(kind: RecordKind) -> Result<(), StoreError> {
    if contains(kind) {
        return Err(StoreError::Forbidden(
            "security.policy.authority_requires_publication".into(),
        ));
    }
    Ok(())
}

pub(crate) fn require_archive(
    kind: RecordKind,
    scope: &BookScope,
    change: &RevisionWrite<'_>,
    current: &Value,
) -> Result<(), StoreError> {
    if !contains(kind) && !contains(change.archive_kind) {
        return Ok(());
    }
    let next = change
        .patch
        .get("revision")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if kind != SECURITY_AUTHORITY
        || change.archive_kind != SECURITY_AUTHORITY_REVISION
        || change.id != security_authority_head_id(&scope.book_id)
        || field(&change.archive, "id") != change.guard.expected_revision
        || field(&change.archive, "revision") != change.guard.expected_revision
        || field(&change.archive, "envelope") != field(current, "envelope")
        || next.is_empty()
        || next == change.guard.expected_revision
        || field(&change.archive, "successor") != next
        || change.guard.expires_at_unix_seconds.is_none()
    {
        return Err(StoreError::Conflict(
            "security.policy.authority_archive_mismatch".into(),
        ));
    }
    Ok(())
}

pub(crate) fn require_restore_match(
    existing: Option<&Value>,
    incoming: &Value,
) -> Result<bool, StoreError> {
    match existing {
        None => Ok(true),
        Some(current) if current == incoming => Ok(false),
        Some(_) => Err(StoreError::Conflict(
            "security.policy.authority_restore_conflict".into(),
        )),
    }
}
