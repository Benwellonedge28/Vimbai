//! Read policy associations from the original single-policy attempt schema.

use serde_json::{json, Value};
use vimbai_store::read::text;

pub(crate) fn policy_ids(attempt: &Value) -> Value {
    if let Some(ids) = attempt.get("policy_ids") {
        return ids.clone();
    }
    let id = text(attempt, "policy_id");
    if id.is_empty() {
        json!([])
    } else {
        json!([id])
    }
}
