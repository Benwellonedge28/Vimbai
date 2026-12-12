//! Read live policy pages using the existing scoped query contract.

use serde_json::Value;
use vimbai_store::{BookScope, BookTextQuery, Graph, Records, StoreError};

use crate::zero_trust::POLICY;
use super::model::policy_answer;

/// `GET /policies`: the caller's policies.
pub fn access_policies_held(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
) -> Result<Value, StoreError> {
    const LEGACY_RESPONSE_SIZE: usize = 1000;
    access_policy_page(graph, scope, LEGACY_RESPONSE_SIZE)
}

/// Read a bounded policy page. A cursor in the scope seeks in id order.
pub fn access_policy_page(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    limit: usize,
) -> Result<Value, StoreError> {
    let cursor = scope.after.as_deref();
    let held = Records::new(graph, POLICY).list_by_text(
        scope,
        BookTextQuery {
            equals: None,
            missing: Some("retired"),
            order_by: if cursor.is_some() { "id" } else { "created_at" },
            descending: cursor.is_none(),
            after_id: cursor,
            limit,
        },
    )?;
    Ok(Value::Array(held.iter().map(policy_answer).collect()))
}

