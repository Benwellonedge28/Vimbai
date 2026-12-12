//! Bind a registered device record to the authenticated Book member.

use serde_json::Value;
use vimbai_store::{read::field, BookScope, StoreError};

pub(super) fn require_device_binding(
    scope: &BookScope,
    device: &str,
    record: &Value,
) -> Result<(), StoreError> {
    if field(record, "book_id") != scope.book_id
        || field(record, "member_user_id") != scope.user_id
        || field(record, "device_id") != device
        || field(record, "id") != device
    {
        return Err(super::peer_requirements::not_admitted());
    }
    Ok(())
}
