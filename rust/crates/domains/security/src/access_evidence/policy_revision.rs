//! Match the archived policy and its successor to the signed revision.

use serde_json::Value;
use vimbai_store::{
    read::{field, refused},
    StoreError,
};

use super::integrity::digest_contract::previous_policy_digest;

pub(crate) fn require_revision(archived: &Value, document: &Value) -> Result<(), StoreError> {
    let previous = field(archived, "revision");
    let successor = field(archived, "successor");
    let snapshot = &archived["policy"];
    let previous_digest = previous_policy_digest(snapshot);
    if previous.is_empty()
        || successor.is_empty()
        || previous == successor
        || document["previous_revision"].as_str() != Some(previous)
        || document["revision"].as_str() != Some(successor)
        || field(snapshot, "id") != field(archived, "policy_id")
        || field(snapshot, "revision") != previous
        || field(&document["policy"], "id") != field(archived, "policy_id")
        || field(&document["policy"], "revision") != successor
        || document["previous_policy_sha256"].as_str() != Some(previous_digest.as_str())
    {
        return Err(refused(
            "approval evidence does not match the archived revision",
        ));
    }
    Ok(())
}
