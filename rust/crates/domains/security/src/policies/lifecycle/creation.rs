//! Validate and create the first active policy revision.

use serde_json::{json, Value};
use vimbai_store::{
    read::{flag, optional, refused, text},
    BookScope, Graph, Records, StoreError,
};

use crate::compatibility::legacy_policy::policy_fields;
use crate::policies::validation::validate_flag;
use crate::policies::{model::policy_answer, versioning::revision::stamp_revision};
use crate::{approvals, zero_trust::POLICY};

/// `POST /policies`: set an access policy.
pub fn set_access_policy(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    if text(payload, "resource").is_empty() {
        return Err(refused("resource is required"));
    }
    let id = optional(payload, "id").unwrap_or_else(vimbai_common::ids::service_id);
    let records = Records::new(graph, POLICY);
    match records.get(scope, &id) {
        Ok(_) => return Err(StoreError::Conflict("policy id already exists".into())),
        Err(StoreError::NotFound) => {}
        Err(error) => return Err(error),
    }
    validate_flag(payload, "approval_required")?;
    let mut policy = policy_fields(payload, &id);
    let requires_approval = flag(payload, "approval_required");
    if payload.get("approval_quorum").is_some() && !requires_approval {
        return Err(refused("approval_quorum requires approval_required"));
    }
    policy["approval_required"] = json!(requires_approval);
    if requires_approval {
        policy["approval_quorum"] = json!(approvals::quorum(payload, "approval_quorum", 1)?);
    }
    stamp_revision(&mut policy, scope);
    let created = records.create(scope, &policy)?;
    Ok(policy_answer(&created))
}
