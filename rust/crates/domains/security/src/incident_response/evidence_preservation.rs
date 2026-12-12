//! Verify one signed evidence reference using independently configured Book keys.

use std::num::{NonZeroU64, NonZeroUsize};

use p256::ecdsa::VerifyingKey;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use vimbai_common::hash::sha256_hex;
use vimbai_store::{read::refused, StoreError};

use crate::{
    access_evidence::integrity::verification::verify_with_key,
    cryptographic_policy::{
        domain_separation::DocumentPurpose, hashing_requirements::public_key_id,
        provider_requirements,
    },
    key_policy::security_domains::KeyDomain,
    policies::versioning::epoch::validate_revision,
    resource_security::budgets::ByteBudget,
};

use super::{NoticePolicy, Phase};

pub const ATTESTATION_KIND: &str = DocumentPurpose::IncidentAttestation.kind();

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Checkpoint {
    PreservedOriginal,
    ConfirmedScope,
    SessionsRevoked,
    CredentialDisabled,
    CredentialReplaced,
    PrivilegesReviewed,
    IdentityVerified,
    SigningKeyRevoked,
    ReplacementKeyProvisioned,
    AffectedArtifactsReviewed,
    TrustAnchorsVerified,
    DeviceQuarantined,
    OfflineGrantsRevoked,
    PendingSubmissionsReviewed,
    SynchronizationReconciled,
    BookBoundaryContained,
    ExposureAssessed,
    TenantIsolationVerified,
    PeerIsolated,
    BackupIsolated,
    CleanEnvironmentVerified,
    RestoreSourceVerified,
    RestorationVerified,
    ProtectedHistoryVerified,
    NoticeDispatched,
    NoticeDecisionRecorded,
    ClosureReviewed,
}

/// Trust supplied by the Book's incident orchestration boundary.
pub struct AttestationTrust<'a> {
    pub responder_spki: &'a [u8],
    pub reviewer_spki: &'a [u8],
    pub maximum_document_bytes: NonZeroUsize,
    pub maximum_attestation_seconds: NonZeroU64,
}

pub struct EvidencePolicy {
    domain: KeyDomain,
    responder: VerifyingKey,
    reviewer: VerifyingKey,
    document_bytes: ByteBudget,
    maximum_attestation_seconds: NonZeroU64,
    notice: NoticePolicy,
    digest: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    #[serde(rename = "kind")]
    _kind: String,
    book_id: String,
    organisation_id: Option<String>,
    incident_digest: String,
    previous: String,
    phase: Phase,
    checkpoint: Checkpoint,
    artifact_sha256: String,
    issued_at: u64,
    expires_at: u64,
}

pub(super) struct Verified {
    pub(super) checkpoint: Checkpoint,
    pub(super) artifact: String,
    pub(super) revision: String,
}

impl EvidencePolicy {
    pub fn new(
        domain: KeyDomain,
        trust: AttestationTrust<'_>,
        notice: NoticePolicy,
    ) -> Result<Self, StoreError> {
        let responder = provider_requirements::verification_key(trust.responder_spki)?;
        let reviewer = provider_requirements::verification_key(trust.reviewer_spki)?;
        let responder_id = public_key_id(&responder);
        let reviewer_id = public_key_id(&reviewer);
        if responder_id == reviewer_id {
            return Err(refused("security.incident.independent_reviewer_required"));
        }
        let digest = sha256_hex(
            json!([
                "vimbai.incident-policy.v1",
                domain.book_id(),
                domain.organisation_id(),
                responder_id,
                reviewer_id,
                trust.maximum_attestation_seconds,
                trust.maximum_document_bytes,
                notice,
            ])
            .to_string()
            .as_bytes(),
        );
        Ok(Self {
            domain,
            responder,
            reviewer,
            notice,
            digest,
            document_bytes: ByteBudget::new(trust.maximum_document_bytes),
            maximum_attestation_seconds: trust.maximum_attestation_seconds,
        })
    }

    pub fn digest(&self) -> &str {
        &self.digest
    }
    pub fn domain(&self) -> &KeyDomain {
        &self.domain
    }
    pub fn notice(&self) -> NoticePolicy {
        self.notice
    }

    pub(super) fn verify(
        &self,
        source: &str,
        incident: &str,
        previous: &str,
        phase: Phase,
        now: u64,
        checkpoint: Checkpoint,
    ) -> Result<Verified, StoreError> {
        let invalid = || refused("security.incident.invalid_attestation");
        if !self.document_bytes.contains(source.len()) {
            return Err(invalid());
        }
        let envelope: Value = serde_json::from_str(source).map_err(|_| invalid())?;
        let notice = matches!(
            checkpoint,
            Checkpoint::NoticeDispatched | Checkpoint::NoticeDecisionRecorded
        );
        let key = if (phase == Phase::Remediated && !notice)
            || checkpoint == Checkpoint::ClosureReviewed
        {
            &self.reviewer
        } else {
            &self.responder
        };
        let payload = verify_with_key(key, &envelope, DocumentPurpose::IncidentAttestation)?;
        let document: Document = serde_json::from_value(payload).map_err(|_| invalid())?;
        if document.book_id != self.domain.book_id()
            || document.organisation_id.as_deref() != self.domain.organisation_id()
            || document.incident_digest != incident
            || document.previous != previous
            || document.phase != phase
            || document.checkpoint != checkpoint
            || document.issued_at > now
            || document.expires_at <= now
            || document.expires_at.saturating_sub(document.issued_at)
                > self.maximum_attestation_seconds.get()
            || document.issued_at >= document.expires_at
        {
            return Err(invalid());
        }
        validate_revision(&document.artifact_sha256).map_err(|_| invalid())?;
        let signed = envelope["payload"].as_str().ok_or_else(invalid)?;
        Ok(Verified {
            checkpoint,
            artifact: document.artifact_sha256,
            revision: sha256_hex(signed.as_bytes()),
        })
    }
}
