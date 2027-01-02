//! A reconciliation's own id, kept apart from any reference the sources use, and the same for a retry of the same request. It is the
//! kernel's SHA-256 of the request's key, so it does not change between builds.

use serde_json::json;
use vimbai_ledger_core::hash_chain::compute_entry_hash;

use crate::reconciliation::request::ReconciliationRequest;

pub fn id(request: &ReconciliationRequest) -> String {
    let digest = compute_entry_hash("", &json!({ "reconciliation": request.key() }))
        .unwrap_or_else(|reason| reason);
    format!(
        "reconciliation-{}",
        digest.chars().take(16).collect::<String>()
    )
}
