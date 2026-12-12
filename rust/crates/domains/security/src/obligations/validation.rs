//! Resolve only obligation combinations the manual posting boundary can enforce.

use vimbai_store::StoreError;

use crate::evaluation::{ProtectedDecision, Verdict};

use super::{
    authentication,
    model::{JournalObligations, Obligation},
};

pub(crate) fn manual_journal(
    decision: &ProtectedDecision,
) -> Result<JournalObligations, StoreError> {
    authentication::require_resolved(decision)?;
    let approval = decision.obligations().contains(&Obligation::Approval);
    if !matches!(
        (decision.verdict(), approval),
        (Verdict::Permit, false) | (Verdict::ApprovalRequired, true)
    ) {
        return Err(StoreError::Forbidden(
            "journal security permit or required evidence is unavailable".into(),
        ));
    }
    Ok(JournalObligations {
        warning: decision.obligations().contains(&Obligation::Warning),
        approval,
    })
}
