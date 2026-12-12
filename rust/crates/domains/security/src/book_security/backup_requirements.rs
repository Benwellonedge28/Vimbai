//! Require Book-bound backup keys and separately retained ledger verification.

use vimbai_store::StoreError;

use crate::{
    key_policy::security_domains::KeyDomain,
    verification::{
        evidence_verification::SignedLedgerCheckpoint, policy_verification::LedgerCheckpointPin,
    },
};

pub(crate) fn require_book_recovery(
    domain: &KeyDomain,
    checkpoint: &SignedLedgerCheckpoint,
    pin: &LedgerCheckpointPin,
    now: u64,
) -> Result<(), StoreError> {
    if domain != checkpoint.domain() {
        return Err(StoreError::Forbidden(
            "ledger recovery checkpoint belongs to a different Book".into(),
        ));
    }
    checkpoint.require_current(now)?;
    pin.require_retained(checkpoint)
}

pub fn metadata_restore_refusal() -> StoreError {
    StoreError::Conflict(
        "protected ledger recovery requires an authenticated archive and a retained checkpoint"
            .into(),
    )
}
