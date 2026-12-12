//! Advance retained checkpoint state only after checking both prefixes of the recovered journal.

use vimbai_store::StoreError;

use super::{
    evidence_verification::SignedLedgerCheckpoint, policy_verification::LedgerCheckpointPin,
    transaction_verification::LedgerPrefix,
};

pub fn advance_checkpoint(
    retained: &LedgerCheckpointPin,
    previous: &SignedLedgerCheckpoint,
    next: &SignedLedgerCheckpoint,
    witnessed_previous: &LedgerPrefix,
    witnessed_next: &LedgerPrefix,
    now: u64,
) -> Result<LedgerCheckpointPin, StoreError> {
    retained.require_retained(previous)?;
    previous.require_current(now)?;
    next.require_current(now)?;
    if next.domain() != previous.domain()
        || next.key_id() != previous.key_id()
        || previous.sequence().checked_add(1) != Some(next.sequence())
        || next.predecessor() != Some(previous.digest())
        || next.issued_at() < previous.issued_at()
        || next.prefix().entries() < previous.prefix().entries()
    {
        return Err(StoreError::Conflict(
            "ledger checkpoint is not an authorised successor".into(),
        ));
    }
    previous.prefix().require_match(witnessed_previous)?;
    next.prefix().require_match(witnessed_next)?;
    if next.prefix().entries() == previous.prefix().entries() {
        previous.prefix().require_match(next.prefix())?;
    }
    Ok(LedgerCheckpointPin::from_verified_checkpoint(next))
}
