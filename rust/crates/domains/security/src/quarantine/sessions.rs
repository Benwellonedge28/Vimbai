//! Reject explicitly quarantined hosted sessions using durable session evidence.

use std::collections::BTreeSet;

use vimbai_store::StoreError;

use crate::{
    context::{builder::SecurityContext, provenance::Provenance},
    policies::versioning::epoch::validate_revision,
};

pub(super) fn validate(values: &BTreeSet<String>) -> Result<(), StoreError> {
    values.iter().try_for_each(|value| validate_revision(value))
}

pub(super) fn require_admitted(
    values: &BTreeSet<String>,
    context: &SecurityContext,
) -> Result<(), StoreError> {
    if values.is_empty() || context.provenance() != Provenance::HostedAccessToken {
        return Ok(());
    }
    let fence = context
        .journal_admission()
        .ok_or_else(|| StoreError::Forbidden("security.quarantine.session_unverified".into()))?;
    fence.require_scope(context.scope())?;
    if values.contains(fence.session_id()) {
        return Err(StoreError::Forbidden("security.quarantine.session".into()));
    }
    Ok(())
}
