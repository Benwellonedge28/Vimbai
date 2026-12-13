//! Project an error into a diagnostic safe to include in a public response.

use serde_json::Value;

use crate::foundation::errors::SecurityError;

use super::{context::CorrelationId, machine_readable};

pub fn public_diagnostic(error: SecurityError) -> Value {
    machine_readable::render(error, &CorrelationId::new())
}
