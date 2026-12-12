//! Verify that independently retained receipt evidence is for the active offline stream.

use vimbai_store::{
    offline_confirmation::{OfflineConfirmation, RetainedConfirmation},
    BookScope, StoreError,
};

use crate::{
    offline_security::{
        permissions::lease::VerifiedLease, transactions::sequence_requirements::SequenceAnchor,
    },
    transaction_security::{context_binding, receipts::verification::VerifiedOfflineReceipt},
};

pub(crate) fn require_retained_confirmation(
    confirmation: OfflineConfirmation,
    scope: &BookScope,
    lease: &VerifiedLease,
    observed: Option<&SequenceAnchor>,
    verified: VerifiedOfflineReceipt,
) -> Result<OfflineConfirmation, StoreError> {
    let expected = verified.document;
    let changed = || StoreError::Conflict("security.sync.retained_confirmation_mismatch".into());
    let observed = observed.ok_or_else(changed)?;
    if !context_binding::matches_receipt(&expected, scope, lease)
        || observed.lease_digest() != lease.digest()
        || observed.sequence() < expected.sequence
        || (observed.sequence() == expected.sequence
            && observed.submission_digest() != expected.submission_digest)
    {
        return Err(changed());
    }
    confirmation.with_retained_confirmation(
        scope,
        RetainedConfirmation {
            receipt_id: expected.id,
            sequence: expected.sequence,
            submission_digest: expected.submission_digest,
            journal_id: expected.journal_id,
            journal_hash: expected.journal_hash,
            committed_at_micros: expected.committed_at_micros,
        },
    )
}
