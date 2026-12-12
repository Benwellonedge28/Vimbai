//! Compare a decision's exact binding before re-evaluating fresh state.

use crate::{
    context::builder::SecurityContext,
    enforcement::preconditions,
    evaluation::{
        evaluate_protected, AuthoritySnapshot, EvaluationBudget, ProtectedDecision,
        ProtectedRequest,
    },
    foundation::errors::SecurityError,
};

pub(crate) fn revalidate(
    previous: &ProtectedDecision,
    context: &SecurityContext,
    request: &ProtectedRequest<'_>,
    current: &AuthoritySnapshot<'_>,
    budget: EvaluationBudget,
    now_micros: i64,
) -> Result<ProtectedDecision, SecurityError> {
    preconditions::require_bound_decision(
        previous,
        context,
        request,
        current.revision,
        now_micros,
    )?;
    evaluate_protected(context, request, current, budget, now_micros)
}
