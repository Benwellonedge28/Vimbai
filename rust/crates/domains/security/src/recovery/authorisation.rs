//! Verify independently signed approval of one archive and one isolated publication target.

use std::num::NonZeroUsize;

use serde::Deserialize;
use vimbai_store::StoreError;

use crate::{
    access_evidence::integrity::verification::verify_document,
    cryptographic_policy::domain_separation::DocumentPurpose,
};

use super::{
    failure_model::RecoveryFailure, key_requirements, recovery_policy::PublicationTarget,
    restoration_verification::VerifiedRecovery,
};

pub const RECOVERY_APPROVAL_KIND: &str = DocumentPurpose::LedgerRecoveryApproval.kind();

pub struct RequiredApproval<'a> {
    pub spki_der: &'a [u8],
    pub envelope: &'a str,
    pub max_bytes: NonZeroUsize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    kind: String,
    book_id: String,
    organisation_id: Option<String>,
    archive_id: String,
    dump_sha256: String,
    retained_checkpoint: String,
    provider: String,
    destination_sha256: String,
    issued_at: u64,
    expires_at: u64,
}

pub(crate) struct ApprovedWindow {
    pub issued_at: u64,
    pub expires_at: u64,
}

pub(crate) fn verify(
    recovery: &VerifiedRecovery,
    target: &PublicationTarget,
    supplied: RequiredApproval<'_>,
    now: u64,
) -> Result<ApprovedWindow, StoreError> {
    let invalid = || RecoveryFailure::UnauthorisedPublication.error();
    if supplied.envelope.len() > supplied.max_bytes.get() {
        return Err(invalid());
    }
    key_requirements::require_distinct_approver(supplied.spki_der, &recovery.checkpoint_signer)?;
    let envelope = serde_json::from_str(supplied.envelope).map_err(|_| invalid())?;
    verify_document(
        supplied.spki_der,
        &envelope,
        DocumentPurpose::LedgerRecoveryApproval,
    )
    .map_err(|_| invalid())?;
    let document: Document =
        serde_json::from_str(envelope["payload"].as_str().ok_or_else(invalid)?)
            .map_err(|_| invalid())?;
    if document.kind != RECOVERY_APPROVAL_KIND
        || document.book_id != recovery.manifest.book_id()
        || document.organisation_id.as_deref() != recovery.manifest.organisation_id()
        || document.archive_id != recovery.manifest.archive_id()
        || document.dump_sha256 != recovery.manifest.dump_sha256()
        || document.retained_checkpoint != recovery.checkpoint_digest
        || document.provider != target.provider()
        || document.destination_sha256 != target.digest()
        || document.issued_at > now
        || document.expires_at <= now
    {
        return Err(invalid());
    }
    Ok(ApprovedWindow {
        issued_at: document.issued_at,
        expires_at: document.expires_at,
    })
}
