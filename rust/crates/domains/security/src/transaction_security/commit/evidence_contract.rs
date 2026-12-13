//! Verify a workflow provider's approval of an exact journal command.

use serde::Deserialize;
use vimbai_store::{
    journal_security::{JournalApprovalGuard, VerifiedReview},
    StoreError,
};

use crate::{
    context::builder::SecurityContext,
    cryptographic_policy::domain_separation::DocumentPurpose,
    obligations::{expiration, verification},
    policies::registry::StoredAuthority,
    transaction_security::replay::{idempotency_contract, request_binding},
};

use super::{decision_freshness, preconditions};

pub const JOURNAL_APPROVAL_KIND: &str = DocumentPurpose::JournalApproval.kind();

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    kind: String,
    approval_id: String,
    book_id: String,
    organisation_id: Option<String>,
    maker_id: String,
    reviewers: Vec<String>,
    operation: String,
    operation_key_sha256: String,
    command_sha256: String,
    authority_revision: String,
    approved_at: u64,
    expires_at: u64,
}

pub(crate) fn verify(
    context: &SecurityContext,
    authority: &StoredAuthority,
    canonical: &[u8],
    idempotency_key: &str,
    signed: &str,
    now_micros: i64,
) -> Result<JournalApprovalGuard, StoreError> {
    decision_freshness::require_fresh_authority(context, authority, now_micros)?;
    let policy = authority.journal_approval().ok_or_else(invalid)?;
    let document: Document = verification::verify_journal(policy, signed)?;
    let key = idempotency_contract::require_key(Some(idempotency_key))?;
    let key_digest = request_binding::digest(key.as_bytes());
    let command_digest = request_binding::digest(canonical);
    if document.kind != JOURNAL_APPROVAL_KIND
        || document.operation != "journal:post"
        || document.book_id != context.scope().book_id
        || document.organisation_id.as_deref() != context.organisation().id()
        || document.maker_id != context.actor().id()
        || document.command_sha256 != command_digest
        || document.operation_key_sha256 != key_digest
        || document.authority_revision != authority.revision_digest()
    {
        return Err(invalid());
    }
    let (approved_at, expiry) = expiration::checked_window(
        document.approved_at,
        document.expires_at,
        now_micros,
        policy.max_validity_seconds,
    )?;
    let deadline = preconditions::reviewer_deadline(
        authority,
        context,
        &document.reviewers,
        policy.required_reviewers.get(),
        approved_at,
        now_micros,
        expiry,
    )?;
    JournalApprovalGuard::from_verified_workflow(
        context.scope(),
        document.authority_revision,
        command_digest,
        key_digest,
        deadline,
        signed.to_owned(),
        VerifiedReview {
            id: document.approval_id,
            reviewers: document.reviewers,
            approved_at: document.approved_at,
            expires_at: document.expires_at,
        },
    )
}

fn invalid() -> StoreError {
    StoreError::Forbidden("valid journal approval evidence is required".into())
}
