//! Policy-pinned requirements for an externally reviewed journal.

use std::num::{NonZeroU64, NonZeroUsize};

use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde::Deserialize;
use vimbai_store::{read::refused, StoreError};

use crate::key_policy::provider_requirements::PublicationTrust;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ApprovalPolicyDocument {
    spki_der_base64: String,
    required_reviewers: NonZeroUsize,
    max_validity_seconds: NonZeroU64,
    envelope_bytes: NonZeroUsize,
}

pub(crate) struct ApprovalPolicy {
    pub(crate) verification_key: Vec<u8>,
    pub(crate) required_reviewers: NonZeroUsize,
    pub(crate) max_validity_seconds: NonZeroU64,
    pub(crate) envelope_bytes: NonZeroUsize,
}

impl ApprovalPolicyDocument {
    pub(crate) fn verify(self, trust: PublicationTrust<'_>) -> Result<ApprovalPolicy, StoreError> {
        let verification_key = STANDARD
            .decode(self.spki_der_base64)
            .map_err(|_| refused("invalid journal approval verification key"))?;
        trust.require_separate_key(&verification_key)?;
        Ok(ApprovalPolicy {
            verification_key,
            required_reviewers: self.required_reviewers,
            max_validity_seconds: self.max_validity_seconds,
            envelope_bytes: self.envelope_bytes,
        })
    }
}
