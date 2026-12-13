//! Compatibility projection of a stored simulation attempt.

use serde_json::{json, Value};
use vimbai_store::read::{field, flag, text};

use crate::{compatibility::response_shapes, policies::validation::words};

pub(super) fn attempt_answer(record: &Value) -> Value {
    let mut answer = json!({
        "id": field(record, "id"),
        "user_id": field(record, "subject_user_id"),
        "resource": field(record, "resource"),
        "policy_id": field(record, "policy_id"),
        "user_roles": words(record, "user_roles"),
        "user_clearance": text(record, "user_clearance"),
        "mfa_verified": flag(record, "mfa_verified"),
        "source_ip": field(record, "source_ip"),
        "granted": flag(record, "granted"),
        "timestamp": field(record, "timestamp"),
        "reason": field(record, "reason"),
    });
    if let Some(fields) = answer.as_object_mut() {
        response_shapes::apply_simulation_metadata(fields, record);
    }
    if let Some(actor) = super::actor::recorded_actor(record) {
        answer["actor_user_id"] = json!(actor);
    }
    answer
}
