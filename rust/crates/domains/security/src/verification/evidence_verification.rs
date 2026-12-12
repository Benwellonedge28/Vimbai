//! Verify the exact contents and domain of an independently signed ledger checkpoint.

use std::num::NonZeroUsize;

use serde::{Deserialize, Serialize};
use vimbai_store::{read::refused, StoreError};

use crate::{
    access_evidence::integrity::verification::verify_document,
    cryptographic_policy::{domain_separation::DocumentPurpose, hashing_requirements},
    key_policy::security_domains::KeyDomain,
    policies::versioning::epoch::validate_revision,
};

use super::transaction_verification::LedgerPrefix;

pub const LEDGER_CHECKPOINT_KIND: &str = DocumentPurpose::LedgerCheckpoint.kind();

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Document {
    kind: String,
    book_id: String,
    organisation_id: Option<String>,
    sequence: u64,
    previous_checkpoint: Option<String>,
    prefix: LedgerPrefix,
    issued_at: u64,
    expires_at: u64,
}

/// Signature and declared scope are valid. Matching a retained pin and verifying
/// the journal prefix are separate from interpreting the signed document.
pub struct SignedLedgerCheckpoint {
    domain: KeyDomain,
    key_id: String,
    document: Document,
    digest: String,
}

impl SignedLedgerCheckpoint {
    pub fn domain(&self) -> &KeyDomain {
        &self.domain
    }
    pub fn key_id(&self) -> &str {
        &self.key_id
    }
    pub fn sequence(&self) -> u64 {
        self.document.sequence
    }
    pub fn digest(&self) -> &str {
        &self.digest
    }
    pub fn predecessor(&self) -> Option<&str> {
        self.document.previous_checkpoint.as_deref()
    }
    pub fn prefix(&self) -> &LedgerPrefix {
        &self.document.prefix
    }
    pub fn issued_at(&self) -> u64 {
        self.document.issued_at
    }
    pub fn expires_at(&self) -> u64 {
        self.document.expires_at
    }

    pub fn require_current(&self, now: u64) -> Result<(), StoreError> {
        if now < self.issued_at() || now >= self.expires_at() {
            return Err(StoreError::Conflict(
                "ledger checkpoint is outside its signed lifetime".into(),
            ));
        }
        Ok(())
    }
}

pub fn verify_signed_checkpoint(
    domain: &KeyDomain,
    spki_der: &[u8],
    signed: &str,
    budget: NonZeroUsize,
    now: u64,
) -> Result<SignedLedgerCheckpoint, StoreError> {
    if signed.len() > budget.get() {
        return Err(refused("signed ledger checkpoint exceeds its byte budget"));
    }
    let invalid = || refused("invalid signed ledger checkpoint");
    let envelope: serde_json::Value = serde_json::from_str(signed).map_err(|_| invalid())?;
    verify_document(spki_der, &envelope, DocumentPurpose::LedgerCheckpoint)?;
    let key_id = envelope["key_id"].as_str().ok_or_else(invalid)?.to_owned();
    let payload = envelope["payload"].as_str().ok_or_else(invalid)?;
    let document: Document = serde_json::from_str(payload).map_err(|_| invalid())?;
    if document.kind != LEDGER_CHECKPOINT_KIND
        || document.sequence == 0
        || (document.sequence == 1) != document.previous_checkpoint.is_none()
        || document.issued_at > now
        || document.expires_at <= now
        || document.book_id != domain.book_id()
        || document.organisation_id.as_deref() != domain.organisation_id()
    {
        return Err(invalid());
    }
    if let Some(previous) = &document.previous_checkpoint {
        validate_revision(previous)?;
    }
    document.prefix.validate()?;
    let digest = hashing_requirements::signed_payload_revision(payload);
    Ok(SignedLedgerCheckpoint {
        domain: domain.clone(),
        key_id,
        document,
        digest,
    })
}
