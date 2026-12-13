//! Digest of exact proposed terms and the policy revision they can change.

use serde_json::{json, Value};
use vimbai_common::hash::sha256_hex;
use vimbai_store::{read::field, BookScope};

pub(super) fn digest(scope: &BookScope, proposal: &Value) -> String {
    let deadline = proposal.get("expires_at");
    let mut terms = vec![
        json!(if deadline.is_some() {
            "vimbai.book-access-policy-proposal.v2"
        } else {
            "vimbai.book-access-policy-proposal.v1"
        }),
        json!(scope.book_id),
        json!(field(proposal, "id")),
        json!(field(proposal, "policy_id")),
        json!(field(proposal, "expected_revision")),
        json!(field(proposal, "proposed_by")),
        json!(field(proposal, "operation")),
        json!(field(proposal, "patch")),
    ];
    if let Some(deadline) = deadline {
        terms.push(deadline.clone());
        terms.push(proposal["quorum"].clone());
    }
    sha256_hex(&serde_json::to_vec(&terms).expect("policy proposal terms are serializable"))
}
