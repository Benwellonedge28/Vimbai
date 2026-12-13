//! Persist a simulation attempt in its authorised Book before returning a response.

use serde_json::Value;
use vimbai_store::{BookScope, Graph, Records, StoreError, ACCESS_ATTEMPT};

use super::{context_digest, model::attempt_answer};

pub(crate) fn record_simulation(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    mut fields: Value,
    recorded_at: Option<u64>,
) -> Result<Value, StoreError> {
    if let Some(recorded_at) = recorded_at {
        context_digest::seal(scope, &mut fields, recorded_at)?;
    }
    let created = Records::new(graph, ACCESS_ATTEMPT).create(scope, &fields)?;
    Ok(attempt_answer(&created))
}
