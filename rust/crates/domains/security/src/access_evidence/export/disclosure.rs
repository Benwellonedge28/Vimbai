//! A limited summary for readers who have already independently verified the bundle.

use serde_json::{json, Value};

use super::verification::VerifiedApproval;

impl VerifiedApproval {
    /// Omit people, role details, network policy and the signed document itself.
    pub fn summary(&self) -> Value {
        let document = &self.document;
        json!({
            "book_id": document["book_id"],
            "policy_id": document["policy_id"],
            "archive_id": document["archive_id"],
            "revision": document["revision"],
            "previous_revision": document["previous_revision"],
            "proposal_digest": document["proposal_digest"],
            "quorum": document["quorum"],
            "recorded_at": document["recorded_at"],
        })
    }
}
