//! Verify one scope-bound grant from the configured custodian roster.

use serde::{Deserialize, Serialize};
use vimbai_store::{read::refused, StoreError};

use crate::{
    access_evidence::integrity::verification::verify_with_key,
    cryptographic_policy::domain_separation::DocumentPurpose,
    resource_security::budgets::ByteBudget,
};

use super::{
    authorisation::{GrantScope, KeyUse},
    threshold_policy::CustodyPolicy,
};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    algorithm: String,
    key_id: String,
    payload: String,
    signature: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    #[serde(rename = "kind")]
    _kind: String,
    book_id: String,
    organisation_id: Option<String>,
    archive_id: String,
    backup_key_id: String,
    recipient: String,
    operation: KeyUse,
    destination_sha256: Option<String>,
    retained_checkpoint: String,
    custody_policy_sha256: String,
    custodian_id: String,
    issued_at: u64,
    expires_at: u64,
}

pub(super) fn verify<'a>(
    raw: &str,
    policy: &'a CustodyPolicy,
    scope: &GrantScope<'_>,
    now: u64,
) -> Result<(&'a str, u64), StoreError> {
    let invalid = || refused("security.custody.invalid_signed_grant");
    if !ByteBudget::new(policy.document_bytes).contains(raw.len()) {
        return Err(invalid());
    }
    let envelope: Envelope = serde_json::from_str(raw).map_err(|_| invalid())?;
    let signer = envelope.key_id.as_str();
    let custodian = policy.roster.get(signer).ok_or_else(invalid)?;
    if signer == scope.checkpoint.key_id() || custodian.identity == scope.recipient {
        return Err(StoreError::Forbidden(
            "security.custody.independent_custodian_required".into(),
        ));
    }
    let envelope = serde_json::to_value(envelope).map_err(|_| invalid())?;
    verify_with_key(
        &custodian.key,
        &envelope,
        DocumentPurpose::BackupKeyCustodyGrant,
    )
    .map_err(|_| invalid())?;
    let payload = envelope["payload"].as_str().ok_or_else(invalid)?;
    let document: Document = serde_json::from_str(payload).map_err(|_| invalid())?;
    if document.book_id != policy.domain.book_id()
        || document.organisation_id.as_deref() != policy.domain.organisation_id()
        || document.archive_id != scope.archive
        || document.backup_key_id != scope.key_id
        || document.recipient != scope.recipient
        || document.operation != scope.operation
        || document.destination_sha256.as_deref() != scope.destination
        || document.retained_checkpoint != scope.checkpoint.digest()
        || document.custody_policy_sha256 != policy.digest()
        || document.custodian_id != custodian.identity
        || document.expires_at <= now
        || document.issued_at < scope.checkpoint.issued_at()
        || document
            .expires_at
            .checked_sub(document.issued_at)
            .is_none_or(|duration| duration > policy.maximum_seconds.get())
    {
        return Err(invalid());
    }
    let custody_deadline = custodian.window(document.issued_at, now)?;
    Ok((
        custodian.identity.as_str(),
        document.expires_at.min(custody_deadline),
    ))
}
