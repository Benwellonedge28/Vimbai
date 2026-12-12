//! Issue an approval after the trusted application collects durable workflow votes.

use std::path::Path;

use vimbai_store::{journal_security::JournalSecurityGuard, read::refused, Graph, StoreError};

use crate::{
    access_evidence::integrity::signature_contract::ApprovalSigner,
    concurrency_security::concurrent_approval,
    context::builder::SecurityContext,
    cryptographic_policy::{domain_separation::DocumentPurpose, provider_requirements},
    policies::registry::StoredAuthority,
    transaction_security::replay::idempotency_contract,
};

use super::{payload_binding, verification};

pub struct JournalWorkflowSigner(ApprovalSigner);

pub struct CollectedReview<'a> {
    pub approval_id: &'a str,
    pub reviewers: &'a [String],
    pub approved_at: u64,
    pub expires_at: u64,
}

impl JournalWorkflowSigner {
    pub fn from_file(path: &Path) -> Result<Self, StoreError> {
        ApprovalSigner::from_file(path).map(Self)
    }

    /// The application supplies a collected, read-fenced workflow result.
    #[allow(clippy::too_many_arguments)] // Keep the decision, review and signing inputs explicit at the security boundary.
    pub fn issue(
        &self,
        graph: &(impl Graph + ?Sized),
        decision: JournalSecurityGuard,
        context: &SecurityContext,
        authority: &StoredAuthority,
        canonical: &[u8],
        operation_key: &str,
        review: CollectedReview<'_>,
    ) -> Result<String, StoreError> {
        authority.require_scope(context)?;
        let policy = authority
            .journal_approval()
            .ok_or_else(|| refused("Book has no journal review policy"))?;
        let key = provider_requirements::verification_key(&policy.verification_key)?;
        let operation_key = idempotency_contract::require_key(Some(operation_key))?;
        let document = payload_binding::document(
            context,
            canonical,
            operation_key,
            authority.revision_digest(),
            review.approval_id,
            review.reviewers,
            review.approved_at,
            review.expires_at,
        );
        let signed = self
            .0
            .sign_for(&key, DocumentPurpose::JournalApproval, &document)?
            .to_string();
        let approval = verification::verify_for_release(
            context,
            authority,
            canonical,
            operation_key,
            &signed,
        )?;
        concurrent_approval::verify_release(graph, context.scope(), decision, approval)?;
        Ok(signed)
    }
}
