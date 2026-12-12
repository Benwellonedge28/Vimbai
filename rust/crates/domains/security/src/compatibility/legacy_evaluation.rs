//! Preserve the historical simulation entry point through the shared engine.

use serde_json::Value;
use vimbai_store::{BookScope, Graph, StoreError};

use crate::evaluation::engine::simulate;

/// A compatibility simulation using the first matching policy. This does not authorize access.
pub fn evaluate_access(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    simulate(graph, scope, payload, None, None)
}

