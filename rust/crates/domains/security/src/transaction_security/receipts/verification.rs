//! Independently verify an authoritative offline receipt before changing replica state.

use std::num::NonZeroUsize;

use vimbai_store::{offline_confirmation::receipt_id, read::refused, StoreError};

use crate::{
    access_evidence::integrity::verification::verify_document,
    context::builder::SecurityContext,
    cryptographic_policy::{domain_separation::DocumentPurpose, hashing_requirements},
    foundation::validation::identifier,
    key_policy::security_domains::KeyDomain,
    offline_security::time::trusted_time_contract::TrustedTimeWindow,
    policies::versioning::epoch::validate_revision,
    synchronisation_security::downgrade_protection,
};

use super::model::ReceiptDocument;

pub use crate::transaction_security::envelope::ReplicaEnvelope;

pub struct VerifiedOfflineReceipt {
    pub(crate) document: ReceiptDocument,
    pub(crate) payload_digest: String,
    pub(crate) envelope: String,
}

pub fn verify_offline_receipt(
    raw: &str,
    trusted_spki: &[u8],
    domain: &KeyDomain,
    context: &SecurityContext,
    device: &str,
    time: TrustedTimeWindow,
    limit: NonZeroUsize,
) -> Result<VerifiedOfflineReceipt, StoreError> {
    domain.require_context(context)?;
    let invalid = || refused("offline receipt does not match the admitted submission scope");
    let envelope = downgrade_protection::parse(raw, limit, DocumentPurpose::OfflineJournalReceipt)?;
    verify_document(
        trusted_spki,
        &envelope,
        DocumentPurpose::OfflineJournalReceipt,
    )?;
    let payload = envelope["payload"].as_str().ok_or_else(invalid)?;
    let document: ReceiptDocument = serde_json::from_str(payload).map_err(|_| invalid())?;
    validate_revision(&document.lease_digest)?;
    validate_revision(&document.submission_digest)?;
    validate_revision(&document.journal_hash)?;
    identifier(&document.journal_id).map_err(|_| invalid())?;
    let scope = context.scope();
    let id = receipt_id(scope, device, &document.lease_digest, document.sequence);
    let committed_at =
        u64::try_from(document.committed_at_micros.div_euclid(1_000_000)).map_err(|_| invalid())?;
    if document.id != id
        || document.book_id != scope.book_id
        || document.actor_id != scope.user_id
        || document.organisation_id.as_deref() != context.organisation().id()
        || document.device_id != device
        || document.sequence == 0
        || document.committed_at_micros <= 0
        || committed_at > time.latest()
    {
        return Err(invalid());
    }
    Ok(VerifiedOfflineReceipt {
        document,
        payload_digest: hashing_requirements::signed_payload_revision(payload),
        envelope: raw.to_owned(),
    })
}
