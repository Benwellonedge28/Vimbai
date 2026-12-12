//! Require a complete permit bound to the exact authorised operation.

use vimbai_store::StoreError;

use crate::{
    context::{builder::SecurityContext, policy_snapshot::PolicySnapshot},
    evaluation::{ProtectedDecision, ProtectedRequest},
};

use super::{contract, preconditions};

pub(crate) fn require_permit(
    decision: &ProtectedDecision,
    context: &SecurityContext,
    request: &ProtectedRequest<'_>,
    revision: &PolicySnapshot,
    now_micros: i64,
) -> Result<(), StoreError> {
    contract::require_disclosure(decision)?;
    preconditions::require_bound_decision(decision, context, request, revision, now_micros)
        .map_err(|error| StoreError::Forbidden(error.code().into()))
}
