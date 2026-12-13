//! Require step-up to be established by fresh authentication evidence and reevaluation.

use vimbai_store::StoreError;

use crate::evaluation::{ProtectedDecision, Verdict};

pub(crate) fn require_resolved(decision: &ProtectedDecision) -> Result<(), StoreError> {
    if decision.verdict() == Verdict::StepUpRequired {
        return Err(StoreError::Forbidden(
            "security.authentication.step_up_required".into(),
        ));
    }
    Ok(())
}
