//! Verify the completed proof against the live release context.

use vimbai_common::clock::unix_microseconds;
use vimbai_store::{journal_security::JournalApprovalGuard, StoreError};

use crate::{
    context::builder::SecurityContext, policies::registry::StoredAuthority,
    transaction_security::commit::evidence_contract,
};

pub(super) fn verify_for_release(
    context: &SecurityContext,
    authority: &StoredAuthority,
    canonical: &[u8],
    operation_key: &str,
    envelope: &str,
) -> Result<JournalApprovalGuard, StoreError> {
    let now = unix_microseconds()
        .ok_or_else(|| StoreError::Graph("journal workflow clock unavailable".into()))?;
    evidence_contract::verify(context, authority, canonical, operation_key, envelope, now)
}
