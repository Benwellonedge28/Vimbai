//! Replace a policy through guarded archive-and-activate.

use serde_json::Value;
use vimbai_store::{BookScope, Graph, StoreError};

use crate::compatibility::legacy_policy::policy_fields;
use crate::policies::model::policy_answer;
use super::activation::revise_policy;

/// Replace the active policy and preserve its prior state with the same commit.
pub fn replace_policy(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    policy_id: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    let mut patch = policy_fields(payload, policy_id);
    patch
        .as_object_mut()
        .expect("policy fields form an object")
        .remove("id");
    let changed = revise_policy(graph, scope, policy_id, payload, patch, None)?;
    Ok(policy_answer(&changed.active))
}

