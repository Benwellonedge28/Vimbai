//! Reconstruct missing simulation metadata when reading historical records.

use serde_json::{json, Value};
use vimbai_store::read::or_default;

use super::legacy_attempt;

pub(crate) fn describe_simulation(attempt: &Value) -> Value {
    json!({
        "evaluation_mode": "simulation",
        "authoritative": false,
        "policy_model": or_default(attempt, "policy_model", "legacy"),
        "policy_revisions": attempt.get("policy_revisions").cloned().unwrap_or_else(|| json!([])),
        "policy_ids": legacy_attempt::policy_ids(attempt),
    })
}
