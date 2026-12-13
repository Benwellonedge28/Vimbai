//! Verify a delegated lease using an independent, Book-scoped issuer key.

use std::num::NonZeroU64;

use vimbai_store::{read::refused, StoreError};

use crate::{
    access_evidence::integrity::verification::verify_with_key,
    context::builder::SecurityContext,
    cryptographic_policy::{
        domain_separation::DocumentPurpose, hashing_requirements, provider_requirements,
    },
    delegation::constraints::DelegationConstraints,
    key_policy::security_domains::KeyDomain,
    policies::versioning::epoch::validate_revision,
    synchronisation_security::downgrade_protection,
};

use super::{
    expiration,
    lease::{Document, VerifiedLease},
    restrictions::LeaseRestrictions,
};
use crate::offline_security::{
    authority_model::OfflineAuthority, local_security_context::LocalSecurityContext,
    time::trusted_time_contract::TrustedTimeWindow,
};

pub fn verify_lease(
    raw: &str,
    issuer_public_key: &[u8],
    domain: &KeyDomain,
    local: &LocalSecurityContext<'_>,
    device: &str,
    restrictions: &LeaseRestrictions,
    time: TrustedTimeWindow,
) -> Result<VerifiedLease, StoreError> {
    local.require_authority(OfflineAuthority::SharedReplica)?;
    local.require_current(time)?;
    verify_signed_lease(
        raw,
        issuer_public_key,
        domain,
        local.context(),
        device,
        restrictions,
        time,
    )
}

pub(crate) fn verify_signed_lease(
    raw: &str,
    issuer_public_key: &[u8],
    domain: &KeyDomain,
    context: &SecurityContext,
    device: &str,
    restrictions: &LeaseRestrictions,
    time: TrustedTimeWindow,
) -> Result<VerifiedLease, StoreError> {
    domain.require_context(context)?;
    let invalid = || refused("invalid offline journal lease");
    let envelope =
        downgrade_protection::parse(raw, restrictions.lease_bytes, DocumentPurpose::OfflineLease)?;
    let issuer = provider_requirements::verification_key(issuer_public_key)?;
    verify_with_key(&issuer, &envelope, DocumentPurpose::OfflineLease)?;
    let payload = envelope["payload"].as_str().ok_or_else(invalid)?;
    let document: Document = serde_json::from_str(payload).map_err(|_| invalid())?;
    document.scope.require_matching_admission(context, device)?;
    document
        .scope
        .validate_operations(&restrictions.allowed_operations)?;
    let window = expiration::require_active(
        document.starts_at,
        document.expires_at,
        restrictions.maximum_duration.get(),
        time,
    )?;
    for digest in [
        &document.device_key_id,
        &document.policy_revision,
        &document.revocation_epoch,
    ] {
        validate_revision(digest)?;
    }
    if document.device_key_id == hashing_requirements::public_key_id(&issuer) {
        return Err(invalid());
    }
    let constraints = DelegationConstraints {
        window,
        maximum_operations: NonZeroU64::new(document.maximum_sequence).ok_or_else(invalid)?,
        remaining_hops: 0,
    };
    constraints.require_budget(
        restrictions.maximum_duration.get(),
        restrictions.maximum_commands.get(),
    )?;
    Ok(VerifiedLease {
        digest: hashing_requirements::signed_payload_revision(payload),
        document,
    })
}
