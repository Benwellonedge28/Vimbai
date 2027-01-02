//! Submitting fixes the revision to be reviewed. It is not an approval.

use crate::lifecycle::document_revision::DocumentRevision;
use crate::lifecycle::state::State;
use crate::lifecycle::transition::apply;
use crate::lifecycle::transition_result::Outcome;

pub fn submit(
    from: State,
    revision: u64,
    seen: u64,
    content: &serde_json::Value,
) -> (Outcome, DocumentRevision) {
    (
        apply(from, revision, State::PendingApproval, seen, None),
        DocumentRevision::of(revision, content),
    )
}
