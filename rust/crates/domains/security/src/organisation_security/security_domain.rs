//! Match recovery evidence to the Book's current organisation key domain.

use vimbai_store::StoreError;

use crate::{
    context::builder::SecurityContext, verification::evidence_verification::SignedLedgerCheckpoint,
};

pub(super) fn require_live_domain(
    context: &SecurityContext,
    checkpoint: &SignedLedgerCheckpoint,
    now: u64,
) -> Result<(), StoreError> {
    checkpoint.domain().require_context(context)?;
    checkpoint.require_current(now)
}
