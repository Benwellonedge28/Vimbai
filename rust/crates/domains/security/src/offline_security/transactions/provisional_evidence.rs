//! Carry verified evidence without promoting a replica command to a ledger effect.

use vimbai_common::hash::sha256_hex;
use vimbai_store::{read::refused, StoreError};

use crate::offline_security::{
    permissions::{
        expiration, lease::VerifiedLease, restrictions::LeaseRestrictions, scope::JournalOperation,
    },
    time::trusted_time_contract::TrustedTimeWindow,
};

use super::{
    sequence_requirements::{self, SequenceAnchor, SequenceOutcome},
    signature_requirements,
};

pub struct ProvisionalJournal {
    anchor: SequenceAnchor,
    operation: JournalOperation,
    command: String,
    command_digest: String,
    recorded_at: u64,
    previous_submission: Option<String>,
}

impl ProvisionalJournal {
    pub fn anchor(&self) -> &SequenceAnchor {
        &self.anchor
    }
    pub fn operation(&self) -> JournalOperation {
        self.operation
    }
    pub fn command(&self) -> &str {
        &self.command
    }
    pub fn command_digest(&self) -> &str {
        &self.command_digest
    }
    pub fn recorded_at(&self) -> u64 {
        self.recorded_at
    }
    pub fn previous_submission(&self) -> Option<&str> {
        self.previous_submission.as_deref()
    }
}

/// Save the provisional command and proposed anchor together before resuming sync.
pub fn verify_provisional(
    raw: &str,
    device_public_key: &[u8],
    lease: &VerifiedLease,
    limits: &LeaseRestrictions,
    time: TrustedTimeWindow,
    retained: Option<&SequenceAnchor>,
) -> Result<(ProvisionalJournal, SequenceOutcome), StoreError> {
    let journal = verify_signed_submission(raw, device_public_key, lease, limits, time)?;
    let status = sequence_requirements::verify(
        journal.anchor(),
        journal.previous_submission(),
        lease.maximum_sequence().min(limits.maximum_commands.get()),
        retained,
    )?;
    Ok((journal, status))
}

pub(crate) fn verify_signed_submission(
    raw: &str,
    device_public_key: &[u8],
    lease: &VerifiedLease,
    limits: &LeaseRestrictions,
    time: TrustedTimeWindow,
) -> Result<ProvisionalJournal, StoreError> {
    expiration::require_active(
        lease.starts_at(),
        lease.expires_at(),
        limits.maximum_duration.get(),
        time,
    )?;
    let (submission, digest) =
        signature_requirements::verify(raw, device_public_key, lease, limits)?;
    if submission.recorded_at < lease.starts_at()
        || submission.recorded_at >= lease.expires_at()
        || submission.recorded_at > time.latest()
    {
        return Err(refused(
            "offline record time is outside the admitted validity window",
        ));
    }
    let anchor =
        SequenceAnchor::from_retained_state(submission.lease_digest, submission.sequence, digest)?;
    if anchor.sequence() > lease.maximum_sequence().min(limits.maximum_commands.get()) {
        return Err(refused(
            "offline submission exceeds the admitted lease sequence",
        ));
    }
    Ok(ProvisionalJournal {
        anchor,
        operation: submission.operation,
        command_digest: sha256_hex(submission.command.as_bytes()),
        command: submission.command,
        recorded_at: submission.recorded_at,
        previous_submission: submission.previous_submission,
    })
}
