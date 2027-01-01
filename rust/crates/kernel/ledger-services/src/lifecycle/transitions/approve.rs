//! Approving the exact revision submitted, by someone other than who submitted it.

use crate::lifecycle::document_revision::DocumentRevision;
use crate::lifecycle::lifecycle_policy::reviewer_may_approve;
use crate::lifecycle::revision_binding::still_holds;
use crate::lifecycle::state::State;
use crate::lifecycle::transition::apply;
use crate::lifecycle::transition_result::Outcome;

pub fn approve(
    revision: u64,
    seen: u64,
    submitted: &DocumentRevision,
    now: &DocumentRevision,
    by: &str,
    submitted_by: &str,
) -> Outcome {
    if !still_holds(submitted, now) {
        return Outcome::Denied("the document changed after it was submitted".into());
    }
    if !reviewer_may_approve(submitted_by, by) {
        return Outcome::Denied("the person who submitted a document does not approve it".into());
    }
    apply(
        State::PendingApproval,
        revision,
        State::Approved,
        seen,
        None,
    )
}
