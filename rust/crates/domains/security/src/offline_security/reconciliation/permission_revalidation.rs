//! Recheck replica authority before asking the connected ledger to evaluate the command.

use vimbai_store::{read::refused, StoreError};

use crate::{
    concurrency_security::{commit_preconditions, revocation_epoch},
    context::builder::SecurityContext,
    policies::registry::StoredAuthority,
    transaction_security::commit::decision_freshness,
};

use super::revocation::RevocationState;
use crate::offline_security::{
    permissions::lease::VerifiedLease,
    transactions::{
        commit_requirements::RevalidatedJournal, provisional_evidence::ProvisionalJournal,
    },
};

pub fn revalidate<'a>(
    journal: &'a ProvisionalJournal,
    lease: &VerifiedLease,
    context: &SecurityContext,
    authority: &StoredAuthority,
    revocation: &RevocationState,
    now_micros: i64,
) -> Result<RevalidatedJournal<'a>, StoreError> {
    authority.require_scope(context)?;
    revocation_epoch::required_admission(context)?;
    decision_freshness::require_fresh_authority(context, authority, now_micros)?;
    revocation.require_current(lease, context)?;
    let now = u64::try_from(now_micros.div_euclid(1_000_000))
        .map_err(|_| refused("invalid reconciliation time"))?;
    if lease.book_id() != context.scope().book_id
        || lease.organisation_id() != context.organisation().id()
        || lease.actor_id() != context.actor().id()
        || journal.anchor().lease_digest() != lease.digest()
        || authority.revision_digest() != lease.policy_revision()
        || now < journal.recorded_at()
        || now >= lease.expires_at()
        || !authority.role_permits(
            lease.actor_id(),
            journal.operation().permission(),
            now_micros,
        )
    {
        return Err(StoreError::Forbidden(
            "live authority does not permit this offline journal".into(),
        ));
    }
    let deadline_micros = commit_preconditions::journal_deadline(context, authority, now_micros)?;
    let deadline = u64::try_from(deadline_micros.div_euclid(1_000_000))
        .map_err(|_| refused("invalid reconciliation deadline"))?;
    let checked = RevalidatedJournal::new(journal, deadline.min(lease.expires_at()));
    checked.require_input(journal.command().as_bytes(), now)?;
    Ok(checked)
}
