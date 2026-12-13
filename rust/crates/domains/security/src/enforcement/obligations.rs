//! Resolve manual posting obligations and attach the warning proof to the storage guard.

use vimbai_store::{journal_security::JournalSecurityGuard, StoreError};

use crate::{
    context::builder::SecurityContext,
    evaluation::{ProtectedDecision, ProtectedRequest},
    obligations::{audit, satisfaction, validation},
    policies::registry::StoredAuthority,
};

pub(crate) fn journal(
    context: &SecurityContext,
    authority: &StoredAuthority,
    request: &ProtectedRequest<'_>,
    decision: &ProtectedDecision,
    key: &str,
    guard: JournalSecurityGuard,
    allow_warning: bool,
) -> Result<(bool, JournalSecurityGuard), StoreError> {
    if !allow_warning {
        return Ok((satisfaction::needs_approval(decision)?, guard));
    }
    let plan = validation::manual_journal(decision)?;
    let guard = if plan.warning {
        let evidence = audit::require(context, authority, request, key)?;
        guard.with_acknowledged_warning(context.scope(), request.canonical_command, &evidence)?
    } else {
        guard
    };
    Ok((plan.approval, guard))
}
