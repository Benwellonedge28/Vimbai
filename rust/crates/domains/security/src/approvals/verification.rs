//! Verify stored proposal integrity and match the reviewer's submitted digest.

use super::transaction_binding::digest;
use serde_json::Value;
use vimbai_store::{read::field, BookScope, StoreError};

pub(super) fn proposal_change(scope: &BookScope, proposal: &Value) -> Result<Value, StoreError> {
    if digest(scope, proposal) != field(proposal, "digest") {
        return Err(StoreError::Graph(
            "stored policy proposal digest is invalid".into(),
        ));
    }
    serde_json::from_str(field(proposal, "patch"))
        .map_err(|_| StoreError::Graph("stored policy proposal is unreadable".into()))
}

pub(super) fn require_review_digest(proposal: &Value, request: &Value) -> Result<(), StoreError> {
    if field(request, "digest") != field(proposal, "digest") {
        return Err(StoreError::Conflict(
            "policy proposal digest did not match".into(),
        ));
    }
    Ok(())
}
