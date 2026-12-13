//! Read separately attributed actors from hosted simulation records.

use serde_json::Value;

pub(super) fn recorded_actor(record: &Value) -> Option<&str> {
    record
        .get("actor_user_id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
}
