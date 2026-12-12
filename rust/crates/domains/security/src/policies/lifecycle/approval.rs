//! Require an independently signed approval of the exact lifecycle publication.

use std::num::NonZeroUsize;

use serde::Deserialize;
use serde_json::Value;
use vimbai_store::{read::refused, StoreError};

use crate::{
    access_evidence::integrity::verification::verify_document, context::builder::SecurityContext,
    cryptographic_policy::domain_separation::DocumentPurpose, foundation::validation::identifier,
    key_policy::provider_requirements::PublicationTrust, resource_security::budgets::ByteBudget,
};

pub const LIFECYCLE_APPROVAL_KIND: &str = DocumentPurpose::BookAuthorityLifecycleApproval.kind();

pub struct LifecycleApproval<'a> {
    pub public_key_spki: &'a [u8],
    pub signed_envelope: &'a str,
    pub document_bytes: NonZeroUsize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Approval {
    #[serde(rename = "kind")]
    _kind: String,
    book_id: String,
    organisation_id: Option<String>,
    publisher_id: String,
    reviewer_id: String,
    current_revision: String,
    candidate_revision: String,
    issued_at: u64,
    expires_at: u64,
}

pub(crate) fn verify(
    trust: PublicationTrust<'_>,
    proof: &LifecycleApproval<'_>,
    context: &SecurityContext,
    current: &str,
    candidate: &str,
    now: u64,
) -> Result<u64, StoreError> {
    trust.require_separate_key(proof.public_key_spki)?;
    let invalid = || refused("security.policy.invalid_lifecycle_approval");
    if !ByteBudget::new(proof.document_bytes).contains(proof.signed_envelope.len()) {
        return Err(invalid());
    }
    let envelope: Value = serde_json::from_str(proof.signed_envelope).map_err(|_| invalid())?;
    verify_document(
        proof.public_key_spki,
        &envelope,
        DocumentPurpose::BookAuthorityLifecycleApproval,
    )?;
    let payload = envelope["payload"].as_str().ok_or_else(invalid)?;
    let approval: Approval = serde_json::from_str(payload).map_err(|_| invalid())?;
    identifier(&approval.reviewer_id).map_err(|_| invalid())?;
    if approval.book_id != context.scope().book_id
        || approval.organisation_id.as_deref() != context.organisation().id()
        || approval.publisher_id != context.actor().id()
        || approval.reviewer_id == approval.publisher_id
        || approval.current_revision != current
        || approval.candidate_revision != candidate
        || approval.issued_at > now
        || approval.expires_at <= now
        || approval.issued_at >= approval.expires_at
    {
        return Err(invalid());
    }
    Ok(approval.expires_at)
}
