//! Bind the adapter precondition to the checked scope, authority and exact command.

use vimbai_store::{journal_security::JournalSecurityGuard, StoreError};

use crate::{
    concurrency_security::{contract::AdmissionRequirement, fencing},
    context::builder::SecurityContext,
    evaluation::ProtectedRequest,
    policies::registry::StoredAuthority,
};

pub(crate) fn prepare(
    context: &SecurityContext,
    request: &ProtectedRequest<'_>,
    authority: &StoredAuthority,
    checked_at: i64,
    idempotency_key: &str,
) -> Result<JournalSecurityGuard, StoreError> {
    fencing::guard(
        context,
        authority,
        request.canonical_command,
        checked_at,
        idempotency_key,
        AdmissionRequirement::UseAvailable,
    )
}
