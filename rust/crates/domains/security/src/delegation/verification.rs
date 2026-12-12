//! Verify the leaf delegate's proof of possession for one exact operation.

use std::num::{NonZeroU64, NonZeroUsize};

use serde::Deserialize;
use serde_json::Value;
use vimbai_common::hash::sha256_hex;
use vimbai_store::{read::refused, StoreError};

use crate::{
    access_evidence::integrity::verification::verify_with_key,
    context::builder::SecurityContext,
    cryptographic_policy::{
        domain_separation::DocumentPurpose, hashing_requirements, provider_requirements,
    },
    foundation::validation::identifier,
    offline_security::time::trusted_time_contract::TrustedTimeWindow,
    resource_security::budgets::ByteBudget,
};

use super::{
    chains::{QuotaLimit, VerifiedChain},
    revocation::DelegationRevocations,
};

pub struct OperationChallenge<'a> {
    /// The execution host issues and consumes the nonce through its own trusted state.
    pub nonce: &'a str,
    pub expires_at: u64,
    pub device_id: Option<&'a str>,
    pub operation: &'a str,
    pub command: &'a [u8],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Proof {
    #[serde(rename = "kind")]
    _kind: String,
    grant_digest: String,
    nonce: String,
    command_sha256: String,
    operation: String,
    device_id: Option<String>,
    ordinal: NonZeroU64,
}

#[derive(Debug)]
pub struct VerifiedOperation {
    grants: Vec<String>,
    usage: Vec<QuotaLimit>,
    nonce: String,
    ordinal: u64,
    deadline: u64,
}

impl VerifiedOperation {
    pub fn grants(&self) -> &[String] {
        &self.grants
    }
    pub fn quotas(&self) -> &[QuotaLimit] {
        &self.usage
    }
    pub fn nonce(&self) -> &str {
        &self.nonce
    }
    pub fn ordinal(&self) -> u64 {
        self.ordinal
    }
    pub fn deadline(&self) -> u64 {
        self.deadline
    }
}

/// Check the signed challenge response. An authoritative executor still has to
/// consume the nonce and charge quotas under every ancestor in its write fence.
#[allow(clippy::too_many_arguments)] // Keep proof, authority and revocation inputs explicit at the verification boundary.
pub fn verify_operation(
    chain: &VerifiedChain,
    context: &SecurityContext,
    challenge: &OperationChallenge<'_>,
    envelope: &str,
    leaf_spki: &[u8],
    maximum_proof_bytes: NonZeroUsize,
    time: TrustedTimeWindow,
    authority_revision: &str,
    revocations: &DelegationRevocations,
) -> Result<VerifiedOperation, StoreError> {
    let invalid = || refused("delegation proof does not match the requested operation");
    chain.require_current(authority_revision, revocations)?;
    let leaf = &chain.leaf;
    leaf.scope.domain().require_context(context)?;
    leaf.constraints.window.require_current(time)?;
    identifier(challenge.nonce).map_err(|_| invalid())?;
    let earliest = i64::try_from(time.earliest()).map_err(|_| invalid())?;
    let latest = i64::try_from(time.latest()).map_err(|_| invalid())?;
    context
        .require_current(earliest)
        .and_then(|_| context.require_current(latest))
        .map_err(|_| invalid())?;
    if context.actor().id() != chain.delegate()
        || !leaf.scope.permits(challenge.device_id, challenge.operation)
        || time.latest() >= challenge.expires_at
        || !ByteBudget::new(maximum_proof_bytes).contains(envelope.len())
        || !ByteBudget::new(maximum_proof_bytes).contains(leaf_spki.len())
    {
        return Err(invalid());
    }
    let key = provider_requirements::verification_key(leaf_spki)?;
    if hashing_requirements::public_key_id(&key) != leaf.delegate_key {
        return Err(invalid());
    }
    let signed: Value = serde_json::from_str(envelope).map_err(|_| invalid())?;
    verify_with_key(&key, &signed, DocumentPurpose::DelegationOperationProof)?;
    let proof: Proof = serde_json::from_str(signed["payload"].as_str().ok_or_else(invalid)?)
        .map_err(|_| invalid())?;
    if proof.grant_digest != chain.leaf_digest()
        || proof.nonce != challenge.nonce
        || proof.command_sha256 != sha256_hex(challenge.command)
        || proof.operation != challenge.operation
        || proof.device_id.as_deref() != challenge.device_id
        || proof.ordinal > leaf.constraints.maximum_operations
    {
        return Err(invalid());
    }
    let identity_deadline = u64::try_from(context.expires_at()).map_err(|_| invalid())?;
    Ok(VerifiedOperation {
        grants: chain.grants.clone(),
        usage: chain.usage.clone(),
        nonce: proof.nonce,
        ordinal: proof.ordinal.get(),
        deadline: identity_deadline
            .min(leaf.constraints.window.expires_at())
            .min(challenge.expires_at),
    })
}
