//! Bind a collected workflow result to the operation that will consume it.

use serde_json::{json, Value};

use crate::{
    context::builder::SecurityContext,
    transaction_security::{
        commit::evidence_contract::JOURNAL_APPROVAL_KIND, replay::request_binding,
    },
};

#[allow(clippy::too_many_arguments)] // Each signed document field is an explicit bounded input.
pub(super) fn document(
    context: &SecurityContext,
    canonical: &[u8],
    operation_key: &str,
    authority_revision: &str,
    approval_id: &str,
    reviewers: &[String],
    approved_at: u64,
    expires_at: u64,
) -> Value {
    json!({
        "kind": JOURNAL_APPROVAL_KIND, "approval_id": approval_id,
        "book_id": context.scope().book_id, "organisation_id": context.organisation().id(),
        "maker_id": context.actor().id(), "reviewers": reviewers, "operation": "journal:post",
        "operation_key_sha256": request_binding::digest(operation_key.as_bytes()),
        "command_sha256": request_binding::digest(canonical), "authority_revision": authority_revision,
        "approved_at": approved_at, "expires_at": expires_at,
    })
}
