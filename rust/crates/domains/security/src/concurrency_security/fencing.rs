//! Build a native security fence from the exact scope, epoch and command.

use vimbai_store::{journal_security::JournalSecurityGuard, StoreError};

use crate::{
    context::builder::SecurityContext,
    enforcement::revocation,
    policies::registry::StoredAuthority,
    transaction_security::replay::{idempotency_contract, request_binding},
};

use super::{
    contract::AdmissionRequirement, decision_epoch::DecisionEpoch, policy_epoch::PolicyEpoch,
};

pub(crate) fn guard(
    context: &SecurityContext,
    authority: &StoredAuthority,
    canonical_command: &[u8],
    checked_at: i64,
    operation: &str,
    admission: AdmissionRequirement,
) -> Result<JournalSecurityGuard, StoreError> {
    authority.require_scope(context)?;
    authority.containment.require_context(context)?;
    authority.containment.require_command(canonical_command)?;
    let epoch = DecisionEpoch::capture(context, authority, checked_at)?;
    let policy = PolicyEpoch::admit(context, authority)?;
    let key = idempotency_contract::require_key(Some(operation))?;
    let guard = JournalSecurityGuard::from_authorised_command(
        context.scope(),
        policy.revision,
        policy.envelope,
        &request_binding::digest(canonical_command),
        epoch.checked_at,
        epoch.deadline,
        key,
    )?;
    revocation::bind_journal_admission(context, admission, guard)
}
