//! Check an earlier decision against the current operation and authority.

use crate::{
    concurrency_security::toctou,
    context::builder::SecurityContext,
    evaluation::{AuthoritySnapshot, EvaluationBudget, ProtectedDecision, ProtectedRequest},
    foundation::errors::SecurityError,
};

/// Re-evaluate a previously evaluated operation using fresh state from the
/// executor's consistency fence. Approvals and audit must be applied separately.
pub fn recheck_protected(
    previous: &ProtectedDecision,
    context: &SecurityContext,
    request: &ProtectedRequest<'_>,
    current: &AuthoritySnapshot<'_>,
    budget: EvaluationBudget,
    now_micros: i64,
) -> Result<ProtectedDecision, SecurityError> {
    toctou::revalidate(previous, context, request, current, budget, now_micros)
}
