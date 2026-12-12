//! Connect trusted recovery configuration to decryption, placement and disclosure checks.

use serde::Deserialize;
use serde_json::Value;
use vimbai_store::StoreError;

use crate::{
    key_policy::security_domains::KeyDomain, recovery::degraded_operation::RecoveryOperation,
};

use super::{
    classification_policy::{self, RecoveryOutput},
    disclosure_policy::EvidenceDisclosure,
    encryption_policy, redaction,
    residency_policy::ResidencyPolicy,
    retention_policy::ArchiveRetention,
    trust_model::{self, ProcessingEndpoint, TrustModel},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecoveryProtection {
    book_id: String,
    organisation_id: Option<String>,
    trust_model: TrustModel,
    endpoint: ProcessingEndpoint,
    residency: ResidencyPolicy,
    evidence: EvidenceDisclosure,
    retention: ArchiveRetention,
}

impl RecoveryProtection {
    pub fn require_processing(
        &self,
        domain: &KeyDomain,
        operation: RecoveryOperation,
    ) -> Result<(), StoreError> {
        if self.book_id != domain.book_id()
            || self.organisation_id.as_deref() != domain.organisation_id()
        {
            return Err(StoreError::Forbidden(
                "security.recovery.protection_scope_mismatch".into(),
            ));
        }
        trust_model::require_decryption(self.trust_model, self.endpoint)?;
        self.residency.validate()?;
        if matches!(
            classification_policy::for_operation(operation),
            RecoveryOutput::ApprovalCandidate
        ) {
            self.evidence.require_candidate()?;
        }
        Ok(())
    }

    pub fn require_destination(
        &self,
        operation: RecoveryOperation,
        digest: &str,
    ) -> Result<(), StoreError> {
        let protection = self.residency.protection(digest)?;
        encryption_policy::require_protection(
            classification_policy::for_operation(operation),
            protection,
        )
    }

    pub fn require_archive_age(&self, sealed_at: Option<u64>, now: u64) -> Result<(), StoreError> {
        self.retention.require_current(sealed_at, now)
    }

    pub fn disclose_evidence(&self, evidence: Value) -> Result<Value, StoreError> {
        redaction::recovery_evidence(evidence, self.evidence)
    }
}
