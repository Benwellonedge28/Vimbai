//! Verify signed control observations from the independently configured evidence issuer.

use p256::ecdsa::VerifyingKey;
use serde::{de::DeserializeOwned, Deserialize};
use serde_json::Value;
use vimbai_store::{read::refused, StoreError};

use crate::{
    access_evidence::integrity::verification::verify_with_key,
    cryptographic_policy::domain_separation::DocumentPurpose,
    policies::versioning::epoch::validate_revision, resource_security::budgets::ByteBudget,
};

use super::{AssessmentPolicy, Control};

pub const OBSERVATION_KIND: &str = DocumentPurpose::ControlObservation.kind();

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Scope {
    book_id: String,
    organisation_id: Option<String>,
    assessment: String,
    pub(crate) control: Control,
    pub(crate) artifact_sha256: String,
}

impl Scope {
    pub(crate) fn require_policy(&self, policy: &AssessmentPolicy) -> Result<(), StoreError> {
        if self.book_id != policy.domain.book_id()
            || self.organisation_id.as_deref() != policy.domain.organisation_id()
            || self.assessment != policy.digest()
            || !policy.requirements.contains_key(&self.control)
        {
            return Err(refused("security.compliance.evidence_scope_mismatch"));
        }
        validate_revision(&self.artifact_sha256)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Outcome {
    Passed,
    Failed,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Observation {
    #[serde(rename = "kind")]
    _kind: String,
    pub(crate) scope: Scope,
    pub(crate) observed_at: u64,
    pub(crate) outcome: Outcome,
}

pub(crate) fn decode<T: DeserializeOwned>(
    bytes: &str,
    allowance: ByteBudget,
    key: &VerifyingKey,
    purpose: DocumentPurpose,
) -> Result<T, StoreError> {
    let invalid = || refused("security.compliance.invalid_signed_evidence");
    if !allowance.contains(bytes.len()) {
        return Err(invalid());
    }
    let envelope: Value = serde_json::from_str(bytes).map_err(|_| invalid())?;
    let document = verify_with_key(key, &envelope, purpose)?;
    serde_json::from_value(document).map_err(|_| invalid())
}
