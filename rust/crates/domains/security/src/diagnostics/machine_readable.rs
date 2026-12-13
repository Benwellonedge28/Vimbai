//! Render exclusively service-generated metadata for a public response.

use serde_json::{json, Value};

use crate::foundation::errors::SecurityError;

use super::{codes, context::CorrelationId, redaction, remediation, severity};

pub(super) fn render(error: SecurityError, correlation: &CorrelationId) -> Value {
    json!({
        "error": redaction::public_message(error),
        "code": codes::stable_code(error),
        "severity": severity::level(error),
        "recovery_action": remediation::action(error),
        "correlation_id": correlation.as_str(),
    })
}
