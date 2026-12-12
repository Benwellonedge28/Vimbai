//! Historical defaults and accepted shapes for existing policy writes.

use serde_json::{json, Value};
use vimbai_store::read::{flag, or_default, text};

use crate::policies::validation::words;

/// A policy as it is stored, from whatever the caller sent.
pub(crate) fn policy_fields(payload: &Value, id: &str) -> Value {
    let clearance = or_default(payload, "required_clearance", "standard");
    let mfa_required = match payload.get("mfa_required") {
        None | Some(Value::Null) => true,
        Some(_) => flag(payload, "mfa_required"),
    };
    json!({
        "id": id,
        "resource": text(payload, "resource"),
        "required_roles": words(payload, "required_roles"),
        "required_clearance": clearance,
        "mfa_required": mfa_required,
        "ip_whitelist": words(payload, "ip_whitelist"),
        "created_at": text(payload, "created_at"),
    })
}

