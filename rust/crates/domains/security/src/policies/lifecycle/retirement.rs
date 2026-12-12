//! Retire a policy while retaining its preceding revision.

use serde_json::{json, Value};
use vimbai_store::{BookScope, Graph, StoreError};

use crate::policies::versioning::revision::policy_revision;
use super::activation::revise_policy;

/// Retire a policy while preserving its revision history.
pub fn delete_policy(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    policy_id: &str,
) -> Result<Value, StoreError> {
    retire_policy(graph, scope, policy_id, &Value::Null)
}

/// Retire the current revision or require an exact revision token when supplied.
pub fn retire_policy(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    policy_id: &str,
    request: &Value,
) -> Result<Value, StoreError> {
    let changed = revise_policy(
        graph,
        scope,
        policy_id,
        request,
        json!({"retired": true}),
        None,
    )?;
    Ok(
        json!({ "deleted": true, "policy_id": policy_id, "revision": policy_revision(&changed.active) }),
    )
}

