//! Distinguish a permit from a decision that requires reviewed evidence.

use vimbai_store::StoreError;

use crate::evaluation::{Obligation, ProtectedDecision, Verdict};

use super::authentication;

pub(crate) fn needs_approval(decision: &ProtectedDecision) -> Result<bool, StoreError> {
    authentication::require_resolved(decision)?;
    match (decision.verdict(), decision.obligations()) {
        (Verdict::Permit, []) => Ok(false),
        (Verdict::ApprovalRequired, [Obligation::Approval]) => Ok(true),
        _ => Err(StoreError::Forbidden(
            "journal security permit or required evidence is unavailable".into(),
        )),
    }
}
