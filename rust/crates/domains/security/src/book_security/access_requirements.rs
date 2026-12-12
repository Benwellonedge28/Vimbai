//! Evaluate a Book disclosure against the active signed authority and live admission.

use vimbai_store::{journal_security::JournalSecurityGuard, StoreError};

use crate::{
    context::builder::SecurityContext,
    enforcement::{decision_binding, freshness},
    evaluation::{evaluate_protected, EvaluationBudget, ProtectedRequest},
    foundation::results,
    ledger_security::evidence_binding,
    policies::registry::StoredAuthority,
};

pub(crate) fn authorise(
    context: &SecurityContext,
    authority: &StoredAuthority,
    request: &ProtectedRequest<'_>,
    budget: EvaluationBudget,
) -> Result<JournalSecurityGuard, StoreError> {
    let key = vimbai_common::hash::sha256_hex(request.canonical_command);
    authorise_with_key(context, authority, request, budget, &key)
}

pub(crate) fn authorise_with_key(
    context: &SecurityContext,
    authority: &StoredAuthority,
    request: &ProtectedRequest<'_>,
    budget: EvaluationBudget,
    key: &str,
) -> Result<JournalSecurityGuard, StoreError> {
    let snapshot = authority.for_context(context)?;
    let now = freshness::disclosure_time(context)?;
    let decision =
        evaluate_protected(context, request, &snapshot, budget, now).map_err(results::forbidden)?;
    decision_binding::require_permit(&decision, context, request, snapshot.revision, now)?;
    evidence_binding::prepare(context, request, authority, now, key)
}
