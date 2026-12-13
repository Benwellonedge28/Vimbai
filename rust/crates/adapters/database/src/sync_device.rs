//! Device state interpreted consistently at native sync and offline ledger commit boundaries.

use serde_json::{json, Value};

use crate::{read::field, BookScope, RecordKind, StoreError, SYNC_DEVICE};

pub fn require_active(record: &Value) -> Result<(), StoreError> {
    if !record
        .get("active")
        .is_none_or(|flag| flag.as_bool() == Some(true))
        || !record["revoked_at"].is_null()
        || record.get("restored").is_some()
        || !record["quarantine_id"].is_null()
        || !record["quarantined_at_micros"].is_null()
    {
        return Err(not_admitted());
    }
    Ok(())
}

pub(crate) fn require_current(
    scope: &BookScope,
    device: &str,
    fence: &crate::journal_admission::JournalRecordFence,
    row: Option<Value>,
) -> Result<(), StoreError> {
    if fence.kind() != SYNC_DEVICE
        || fence.id() != device
        || fence.book_id() != Some(scope.book_id.as_str())
    {
        return Err(not_admitted());
    }
    let record = row.ok_or_else(not_admitted)?;
    require_owner(&scope.book_id, &scope.user_id, device, &record)?;
    fence.require_current(Some(record))
}

pub fn require_owner(book: &str, actor: &str, id: &str, record: &Value) -> Result<(), StoreError> {
    if id.is_empty()
        || actor.is_empty()
        || field(record, "id") != id
        || field(record, "device_id") != id
        || field(record, "book_id") != book
        || field(record, "member_user_id") != actor
    {
        return Err(not_admitted());
    }
    require_active(record)
}

pub(crate) fn restored(record: &mut Value) -> Result<(), StoreError> {
    let fields = record
        .as_object_mut()
        .ok_or_else(|| StoreError::Invalid("invalid recovered device".into()))?;
    fields.insert("restored".into(), json!(true));
    fields.insert("active".into(), json!(false));
    Ok(())
}

pub(crate) fn require_ordinary_patch(kind: RecordKind, patch: &Value) -> Result<(), StoreError> {
    if kind == SYNC_DEVICE
        && !patch
            .as_object()
            .is_some_and(|fields| fields.keys().all(|key| key == "last_seen_seq"))
    {
        return Err(StoreError::Forbidden(
            "device trust fields require the protected device operation".into(),
        ));
    }
    Ok(())
}

fn not_admitted() -> StoreError {
    StoreError::Forbidden("offline replica device is not admitted".into())
}
