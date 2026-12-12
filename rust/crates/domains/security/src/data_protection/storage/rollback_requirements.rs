//! Reject used or restored checkpoint state that cannot authenticate a new write.

use serde_json::Value;
use vimbai_store::StoreError;

pub(crate) fn require_live_checkpoint(record: &Value) -> Result<(), StoreError> {
    if record.get("restored").is_some() {
        return Err(StoreError::Conflict(
            "offline checkpoint requires verified recovery".into(),
        ));
    }
    Ok(())
}
