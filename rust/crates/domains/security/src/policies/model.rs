//! Stored Book policy fields and their published compatibility representation.

use serde_json::{json, Value};
use vimbai_store::read::{field, flag, text};

use super::{validation::words, versioning::revision::policy_revision};

pub(crate) fn policy_answer(record: &Value) -> Value {
    json!({
        "id": field(record, "id"),
        "resource": field(record, "resource"),
        "required_roles": words(record, "required_roles"),
        "required_clearance": text(record, "required_clearance"),
        "mfa_required": flag(record, "mfa_required"),
        "ip_whitelist": words(record, "ip_whitelist"),
        "created_at": field(record, "created_at"),
        "revision": policy_revision(record),
        "approval_required": flag(record, "approval_required"),
        "approval_quorum": record.get("approval_quorum").and_then(Value::as_u64).unwrap_or(1),
        "revision_actor_id": record.get("revision_actor_id"),
        "revision_recorded_at": record.get("revision_recorded_at"),
    })
}
