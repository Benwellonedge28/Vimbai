//! Independently verify recorded policy approval attestations.

use p256::ecdsa::{signature::Verifier, VerifyingKey};
use serde_json::Value;
use vimbai_store::{read::refused, StoreError};

use crate::cryptographic_policy::{
    domain_separation::DocumentPurpose, downgrade_protection, hashing_requirements,
    provider_requirements, signature_requirements,
};

/// Verify an approval receipt against an independently supplied P-256 SPKI DER public key.
/// The returned payload is the signed document. Callers can match its Book, policy and revision.
pub fn verify_receipt(trusted_public_key: &[u8], receipt: &Value) -> Result<Value, StoreError> {
    verify_document(
        trusted_public_key,
        receipt,
        DocumentPurpose::ApprovalReceipt,
    )
    .map_err(|_| StoreError::Invalid("policy approval receipt could not be verified".into()))
}

pub(crate) fn verify_document(
    trusted_public_key: &[u8],
    envelope: &Value,
    purpose: DocumentPurpose,
) -> Result<Value, StoreError> {
    let key = provider_requirements::verification_key(trusted_public_key)?;
    verify_with_key(&key, envelope, purpose)
}

pub(crate) fn verify_with_key(
    key: &VerifyingKey,
    envelope: &Value,
    purpose: DocumentPurpose,
) -> Result<Value, StoreError> {
    let invalid = || refused("signed security document could not be verified");
    downgrade_protection::require_expected(envelope, purpose)?;
    if envelope["key_id"] != hashing_requirements::public_key_id(key) {
        return Err(invalid());
    }
    let payload = envelope["payload"].as_str().ok_or_else(invalid)?;
    let encoded = envelope["signature"].as_str().ok_or_else(invalid)?;
    let signature = signature_requirements::decode_es256(encoded)?;
    key.verify(payload.as_bytes(), &signature)
        .map_err(|_| invalid())?;
    let document: Value = serde_json::from_str(payload).map_err(|_| invalid())?;
    if document["kind"] != purpose.kind() {
        return Err(invalid());
    }
    Ok(document)
}
