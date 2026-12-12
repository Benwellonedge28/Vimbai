//! Keep reads closed while an obligation cannot be fulfilled at the disclosure boundary.

use vimbai_store::StoreError;

use crate::evaluation::{ProtectedDecision, Verdict};

use super::authentication;

pub(crate) fn require_complete(decision: &ProtectedDecision) -> Result<(), StoreError> {
    authentication::require_resolved(decision)?;
    if decision.verdict() != Verdict::Permit || !decision.obligations().is_empty() {
        return Err(StoreError::Forbidden(
            "protected ledger disclosure is not authorised".into(),
        ));
    }
    Ok(())
}
