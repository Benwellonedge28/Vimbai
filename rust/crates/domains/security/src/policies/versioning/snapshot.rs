//! Read archived policy revisions and their recorded approval evidence.

use serde_json::{json, Value};
use vimbai_store::{read::field, BookScope, BookTextQuery, Graph, Records, StoreError};

use crate::zero_trust::{POLICY, POLICY_ARCHIVE};
use crate::policies::model::policy_answer;

/// Read a page of archived revisions for an active or retired policy.
pub fn policy_history(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    policy_id: &str,
    limit: usize,
) -> Result<Value, StoreError> {
    Records::new(graph, POLICY).get(scope, policy_id)?;
    let rows = Records::new(graph, POLICY_ARCHIVE).list_by_text(
        scope,
        BookTextQuery {
            equals: Some(("policy_id", policy_id)),
            missing: None,
            order_by: "id",
            descending: false,
            after_id: scope.after.as_deref(),
            limit,
        },
    )?;
    let revisions = rows
        .iter()
        .map(|row| project_revision(row, policy_id))
        .collect::<Result<Vec<_>, StoreError>>()?;
    Ok(Value::Array(revisions))
}

pub(crate) fn project_revision(row: &Value, policy_id: &str) -> Result<Value, StoreError> {
    let snapshot: Value = serde_json::from_str(field(row, "snapshot"))
        .map_err(|_| StoreError::Graph("policy revision snapshot is unreadable".into()))?;
    let receipt = row
        .get("signed_receipt")
        .map(|encoded| {
            let encoded = encoded.as_str().ok_or_else(unreadable_receipt)?;
            serde_json::from_str::<Value>(encoded).map_err(|_| unreadable_receipt())
        })
        .transpose()?;
    Ok(json!({
        "id": field(row, "id"),
        "policy_id": policy_id,
        "revision": field(row, "revision"),
        "successor": field(row, "successor"),
        "archived_by": field(row, "archived_by"),
        "archived_at": field(row, "archived_at"),
        "approval": row.get("proposal_id").map(|id| json!({
            "proposal_id": id,
            "digest": field(row, "proposal_digest"),
            "proposed_by": field(row, "proposed_by"),
            "approved_by": field(row, "archived_by"),
            "reviewers": row.get("reviewers"),
            "quorum": row.get("approval_quorum"),
            "expires_at": row.get("approval_expires_at"),
            "receipt": receipt,
        })),
        "policy": policy_answer(&snapshot),
    }))
}

fn unreadable_receipt() -> StoreError {
    StoreError::Graph("stored policy approval receipt is unreadable".into())
}

