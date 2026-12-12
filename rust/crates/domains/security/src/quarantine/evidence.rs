//! Check and disclose the append-only containment receipt for the exact selector.

use serde_json::Value;
use vimbai_store::{read::field, StoreError};

use crate::policies::versioning::epoch::validate_revision;

use super::scope::Selection;

pub(super) fn require_receipt(result: &Value, selection: &Selection<'_>) -> Result<(), StoreError> {
    validate_revision(field(result, "id"))?;
    if field(result, "status") != "quarantined"
        || field(result, "device_id") != selection.device
        || field(result, "reason") != selection.reason.code()
        || result["replacement_device_id"].as_str() != selection.replacement
        || result["quarantined_at_micros"].as_i64().is_none()
    {
        return Err(StoreError::Conflict(
            "device quarantine receipt does not match the operation".into(),
        ));
    }
    Ok(())
}
