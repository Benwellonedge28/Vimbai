//! Verify an evaluated decision against the executor's current operation and evidence.

use crate::{
    context::builder::SecurityContext,
    enforcement::operation_binding::recheck_protected,
    evaluation::{
        AuthoritySnapshot, DecisionOutcome, EvaluationBudget, ProtectedDecision, ProtectedRequest,
    },
    foundation::errors::SecurityError,
};

pub fn verify(
    recorded: &ProtectedDecision,
    context: &SecurityContext,
    request: &ProtectedRequest<'_>,
    authority: &AuthoritySnapshot<'_>,
    budget: EvaluationBudget,
    now_micros: i64,
) -> Result<DecisionOutcome, SecurityError> {
    let reproduced = recheck_protected(recorded, context, request, authority, budget, now_micros)?;
    let outcome = DecisionOutcome::from(recorded);
    if outcome != DecisionOutcome::from(&reproduced) {
        return Err(SecurityError::OperationChanged);
    }
    Ok(outcome)
}
