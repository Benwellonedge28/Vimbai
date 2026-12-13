//! Authorise opening or voting on a review using live protected context.

use vimbai_common::clock::unix_microseconds;
use vimbai_store::{journal_security::JournalSecurityGuard, read::refused, StoreError};

use crate::{
    context::builder::SecurityContext,
    enforcement::obligations,
    evaluation::{evaluate_protected, EvaluationBudget, ProtectedRequest},
    ledger_security::evidence_binding,
    policies::registry::StoredAuthority,
    transaction_security::replay::{idempotency_contract, request_binding},
};

pub struct ReviewTerms {
    pub authority_revision: String,
    pub command_sha256: String,
    pub operation_key_sha256: String,
    pub expires_at: u64,
    pub required_reviewers: usize,
}

pub fn prepare(
    context: &SecurityContext,
    request: &ProtectedRequest<'_>,
    authority: &StoredAuthority,
    budget: EvaluationBudget,
    operation_key: &str,
) -> Result<(ReviewTerms, JournalSecurityGuard), StoreError> {
    if request.permission.resource != "journal"
        || !matches!(request.permission.action.as_str(), "post" | "approve")
    {
        return Err(refused(
            "journal review requires a protected journal operation",
        ));
    }
    let policy = authority
        .journal_approval()
        .ok_or_else(|| refused("Book has no journal review policy"))?;
    let now = unix_microseconds()
        .ok_or_else(|| StoreError::Graph("journal workflow clock unavailable".into()))?;
    let snapshot = authority.for_context(context)?;
    let decision = evaluate_protected(context, request, &snapshot, budget, now)
        .map_err(|error| StoreError::Forbidden(error.code().into()))?;
    let maker_operation = request.permission.action == "post";
    let now_seconds = u64::try_from(now.div_euclid(1_000_000))
        .map_err(|_| refused("invalid journal workflow time"))?;
    let expires_at = now_seconds
        .saturating_add(policy.max_validity_seconds.get())
        .min(authority.expires_at);
    let guard = evidence_binding::prepare(context, request, authority, now, operation_key)?;
    let (needs_approval, guard) = obligations::journal(
        context,
        authority,
        request,
        &decision,
        operation_key,
        guard,
        maker_operation,
    )?;
    if needs_approval != maker_operation {
        return Err(StoreError::Forbidden(
            "journal workflow operation is not authorised".into(),
        ));
    }
    let key = idempotency_contract::require_key(Some(operation_key))?;
    Ok((
        ReviewTerms {
            authority_revision: authority.revision_digest().to_owned(),
            command_sha256: request_binding::digest(request.canonical_command),
            operation_key_sha256: request_binding::digest(key.as_bytes()),
            expires_at,
            required_reviewers: policy.required_reviewers.get(),
        },
        guard,
    ))
}
