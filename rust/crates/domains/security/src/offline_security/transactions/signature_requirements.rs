//! Verify signed offline commands with the device key identified by the lease.

use serde::Deserialize;
use vimbai_store::{read::refused, StoreError};

use crate::{
    access_evidence::integrity::verification::verify_with_key,
    cryptographic_policy::{
        domain_separation::DocumentPurpose, hashing_requirements, provider_requirements,
    },
    synchronisation_security::downgrade_protection,
    transaction_security::{context_binding, validation},
};

use super::super::permissions::{
    lease::VerifiedLease, restrictions::LeaseRestrictions, scope::JournalOperation,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Submission {
    #[serde(rename = "kind")]
    _kind: String,
    pub(super) lease_digest: String,
    pub(super) device_id: String,
    pub(super) sequence: u64,
    pub(super) previous_submission: Option<String>,
    pub(super) operation: JournalOperation,
    pub(super) command: String,
    pub(super) recorded_at: u64,
}

pub(super) fn verify(
    raw: &str,
    public_key: &[u8],
    lease: &VerifiedLease,
    limits: &LeaseRestrictions,
) -> Result<(Submission, String), StoreError> {
    let envelope = downgrade_protection::parse(
        raw,
        limits.submission_bytes,
        DocumentPurpose::OfflineJournalSubmission,
    )?;
    let invalid = || refused("invalid signed offline journal command");
    let key = provider_requirements::verification_key(public_key)?;
    if hashing_requirements::public_key_id(&key) != lease.device_key_id() {
        return Err(invalid());
    }
    verify_with_key(&key, &envelope, DocumentPurpose::OfflineJournalSubmission)?;
    let payload = envelope["payload"].as_str().ok_or_else(invalid)?;
    let submission: Submission = serde_json::from_str(payload).map_err(|_| invalid())?;
    if !context_binding::matches_lease(lease, &submission.device_id, &submission.lease_digest) {
        return Err(invalid());
    }
    validation::require_replica_command(lease, limits, submission.operation, &submission.command)?;
    Ok((
        submission,
        hashing_requirements::signed_payload_revision(payload),
    ))
}
