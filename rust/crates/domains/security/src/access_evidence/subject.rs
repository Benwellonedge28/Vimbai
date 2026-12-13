//! Keep the evaluated synthetic subject separate from the authenticated actor.

use serde_json::Value;
use vimbai_store::{
    read::{refused, text},
    StoreError,
};

pub(crate) fn simulated_user(request: &Value) -> Result<String, StoreError> {
    let subject = text(request, "user_id");
    if subject.is_empty() {
        return Err(refused("user_id is required"));
    }
    Ok(subject)
}

pub(super) fn require_stored(record: &Value) -> Result<(), StoreError> {
    if record["subject_user_id"].as_str().is_none_or(str::is_empty) {
        return Err(super::context_digest::damaged());
    }
    Ok(())
}
