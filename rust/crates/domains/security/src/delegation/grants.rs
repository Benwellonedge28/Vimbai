//! Decode one signed delegation link without accepting a document-supplied trust root.

use std::num::{NonZeroU64, NonZeroUsize};

use serde::Deserialize;
use serde_json::Value;
use vimbai_store::{read::refused, StoreError};

use crate::{
    access_evidence::integrity::verification::verify_with_key,
    cryptographic_policy::{
        domain_separation::DocumentPurpose, hashing_requirements, provider_requirements,
    },
    foundation::validation::identifier,
    key_policy::security_domains::KeyDomain,
    policies::versioning::epoch::validate_revision,
    resource_security::budgets::ByteBudget,
};

use super::{
    constraints::DelegationConstraints, expiration::DelegationWindow, model::VerifiedLink,
    scope::DelegationScope,
};

pub struct SignedGrant<'a> {
    pub envelope: &'a str,
    /// Whether independently supplied or carried alongside the chain, the
    /// key must match the trusted root or the preceding link's key pin.
    pub issuer_spki: &'a [u8],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    #[serde(rename = "kind")]
    _kind: String,
    issuer: String,
    delegate: String,
    delegate_key: String,
    parent: Option<String>,
    policy_revision: String,
    revocation_epoch: String,
    book_id: String,
    organisation_id: Option<String>,
    device_id: Option<String>,
    operations: Vec<String>,
    starts_at: u64,
    expires_at: u64,
    maximum_operations: NonZeroU64,
    remaining_hops: u64,
}

pub(crate) fn verify_link(
    source: &SignedGrant<'_>,
    expected_issuer_key: &str,
    budget: NonZeroUsize,
) -> Result<VerifiedLink, StoreError> {
    let invalid = || refused("delegation grant could not be verified");
    if !ByteBudget::new(budget).contains(source.envelope.len()) {
        return Err(invalid());
    }
    let key = provider_requirements::verification_key(source.issuer_spki)?;
    if hashing_requirements::public_key_id(&key) != expected_issuer_key {
        return Err(invalid());
    }
    let envelope: Value = serde_json::from_str(source.envelope).map_err(|_| invalid())?;
    verify_with_key(&key, &envelope, DocumentPurpose::DelegationGrant)?;
    let encoded = envelope["payload"].as_str().ok_or_else(invalid)?;
    let document: Document = serde_json::from_str(encoded).map_err(|_| invalid())?;
    for principal in [&document.issuer, &document.delegate] {
        identifier(principal).map_err(|_| invalid())?;
    }
    for value in [
        &document.delegate_key,
        &document.policy_revision,
        &document.revocation_epoch,
    ]
    .into_iter()
    .chain(document.parent.as_ref())
    {
        validate_revision(value)?;
    }
    let domain = KeyDomain::new(document.book_id, document.organisation_id)?;
    let scope = DelegationScope::new(domain, document.device_id, document.operations)?;
    let window = DelegationWindow::new(document.starts_at, document.expires_at)?;
    Ok(VerifiedLink {
        issuer: document.issuer,
        delegate: document.delegate,
        delegate_key: document.delegate_key,
        parent: document.parent,
        digest: hashing_requirements::signed_payload_revision(encoded),
        policy_revision: document.policy_revision,
        revocation_epoch: document.revocation_epoch,
        scope,
        constraints: DelegationConstraints {
            window,
            maximum_operations: document.maximum_operations,
            remaining_hops: document.remaining_hops,
        },
    })
}
