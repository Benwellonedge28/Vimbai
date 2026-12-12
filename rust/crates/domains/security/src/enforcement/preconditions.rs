//! Bind a decision to the protected operation before it is consumed.

use crate::{
    context::{builder::SecurityContext, policy_snapshot::PolicySnapshot},
    evaluation::{ProtectedDecision, ProtectedRequest},
    foundation::errors::SecurityError,
};

pub(crate) fn require_bound_decision(
    decision: &ProtectedDecision,
    context: &SecurityContext,
    request: &ProtectedRequest<'_>,
    revision: &PolicySnapshot,
    now_micros: i64,
) -> Result<(), SecurityError> {
    if decision.resource_type != request.permission.resource {
        return Err(SecurityError::OperationChanged);
    }
    decision.binding.require_same_operation(
        context,
        request.resource,
        request.action,
        revision,
        request.canonical_command,
        now_micros.div_euclid(1_000_000),
    )
}
