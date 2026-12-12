//! Validate the requested policy operation and return its normalized patch.

use super::quorum_policy::quorum;
use crate::compatibility::legacy_policy::policy_fields;
use crate::{
    classification::registry::known_rank,
    policies::validation::{validate_flag, validate_words, words},
};
use serde_json::{json, Value};
use vimbai_store::{
    read::{field, flag, refused},
    StoreError,
};

pub(super) fn proposed_patch(
    head: &Value,
    policy_id: &str,
    payload: &Value,
) -> Result<(usize, Value), StoreError> {
    let operation = field(payload, "operation");
    let protected = flag(head, "approval_required");
    let quorum_at_proposal = if protected {
        quorum(head, "approval_quorum", 1)?
    } else {
        1
    };
    let patch = match operation {
        "replace" => replacement(&payload["policy"], policy_id)?,
        "retire" => json!({"retired": true}),
        "require_approval" => {
            if protected {
                return Err(StoreError::Conflict(
                    "policy already requires approval".into(),
                ));
            }
            json!({"approval_required": true, "approval_quorum": quorum(payload, "approval_quorum", 1)?})
        }
        "set_quorum" => {
            let count = quorum(payload, "approval_quorum", 0)?;
            if !protected || count == 0 || count == quorum_at_proposal {
                return Err(refused(
                    "set_quorum requires a different positive quorum on a protected policy",
                ));
            }
            json!({"approval_quorum": count})
        }
        _ => {
            return Err(refused(
                "operation must be replace, retire, require_approval or set_quorum",
            ))
        }
    };
    Ok((quorum_at_proposal, patch))
}

fn replacement(policy: &Value, policy_id: &str) -> Result<Value, StoreError> {
    if field(policy, "resource").trim().is_empty() {
        return Err(refused("proposal policy resource is required"));
    }
    if policy.get("approval_required").is_some() || policy.get("approval_quorum").is_some() {
        return Err(refused(
            "use a require_approval proposal to enable policy approval",
        ));
    }
    known_rank(field(policy, "required_clearance"))?;
    validate_words(policy, "required_roles")?;
    validate_words(policy, "ip_whitelist")?;
    validate_flag(policy, "mfa_required")?;
    if words(policy, "ip_whitelist")
        .iter()
        .any(|address| address.parse::<std::net::IpAddr>().is_err())
    {
        return Err(refused(
            "proposal policy IP whitelist requires literal addresses",
        ));
    }
    let mut patch = policy_fields(policy, policy_id);
    patch
        .as_object_mut()
        .expect("policy fields are an object")
        .remove("id");
    Ok(patch)
}
