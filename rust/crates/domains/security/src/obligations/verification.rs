//! Authenticate an approval envelope under the current policy before using its fields.

use serde::de::DeserializeOwned;
use serde_json::Value;
use vimbai_store::{read::refused, StoreError};

use crate::{
    access_evidence::integrity::verification::verify_document,
    cryptographic_policy::domain_separation::DocumentPurpose,
};

use super::approval::ApprovalPolicy;

pub(crate) fn verify_journal<T: DeserializeOwned>(
    policy: &ApprovalPolicy,
    signed: &str,
) -> Result<T, StoreError> {
    let invalid = || refused("malformed journal approval evidence");
    if signed.len() > policy.envelope_bytes.get() {
        return Err(refused("journal approval exceeds its byte budget"));
    }
    let envelope: Value = serde_json::from_str(signed).map_err(|_| invalid())?;
    verify_document(
        &policy.verification_key,
        &envelope,
        DocumentPurpose::JournalApproval,
    )?;
    // Deserialize the exact signed bytes so duplicate fields in the document are refused.
    let payload = envelope["payload"].as_str().ok_or_else(invalid)?;
    serde_json::from_str(payload).map_err(|_| invalid())
}
