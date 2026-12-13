//! Authorise one manual journal command for a transactional ledger backend.

use vimbai_common::clock::unix_microseconds;
use vimbai_store::{journal_security::JournalSecurityGuard, StoreError};

use crate::{
    context::builder::SecurityContext,
    enforcement::obligations,
    evaluation::{evaluate_protected, EvaluationBudget, ProtectedRequest},
    foundation::results,
    policies::registry::StoredAuthority,
    transaction_security::commit::evidence_contract,
};

use super::{evidence_binding, posting_requirements};

/// The host loads the pinned authority and derives attributes from the validated
/// command. The accounting path must consume this guard with the same command.
pub fn authorise_manual_journal(
    context: &SecurityContext,
    request: &ProtectedRequest<'_>,
    authority: &StoredAuthority,
    budget: EvaluationBudget,
    idempotency_key: &str,
) -> Result<JournalSecurityGuard, StoreError> {
    authorise(
        context,
        request,
        authority,
        budget,
        idempotency_key,
        None,
        false,
    )
}

/// Resolve a required workflow approval without permitting it to override other obligations.
pub fn authorise_reviewed_manual_journal(
    context: &SecurityContext,
    request: &ProtectedRequest<'_>,
    authority: &StoredAuthority,
    budget: EvaluationBudget,
    idempotency_key: &str,
    signed_approval: Option<&str>,
) -> Result<JournalSecurityGuard, StoreError> {
    authorise(
        context,
        request,
        authority,
        budget,
        idempotency_key,
        signed_approval,
        true,
    )
}

fn authorise(
    context: &SecurityContext,
    request: &ProtectedRequest<'_>,
    authority: &StoredAuthority,
    budget: EvaluationBudget,
    idempotency_key: &str,
    signed_approval: Option<&str>,
    allow_warning: bool,
) -> Result<JournalSecurityGuard, StoreError> {
    posting_requirements::require_post_operation(request)?;
    let snapshot = authority.for_context(context)?;
    let now = unix_microseconds()
        .ok_or_else(|| StoreError::Graph("journal security clock unavailable".into()))?;
    let decision =
        evaluate_protected(context, request, &snapshot, budget, now).map_err(results::forbidden)?;
    let guard = evidence_binding::prepare(context, request, authority, now, idempotency_key)?;
    let (required, guard) = obligations::journal(
        context,
        authority,
        request,
        &decision,
        idempotency_key,
        guard,
        allow_warning,
    )?;
    match (required, signed_approval) {
        (false, None) => Ok(guard),
        (false, Some(_)) => Err(StoreError::Invalid(
            "journal approval was supplied for an operation that does not require it".into(),
        )),
        (true, None) => Err(StoreError::Forbidden(
            "valid journal approval evidence is required".into(),
        )),
        (true, Some(signed)) => {
            let approval = evidence_contract::verify(
                context,
                authority,
                request.canonical_command,
                idempotency_key,
                signed,
                now,
            )?;
            guard.with_workflow_approval(approval)
        }
    }
}
