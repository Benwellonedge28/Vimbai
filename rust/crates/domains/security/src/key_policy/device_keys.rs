//! Scope trusted offline verification keys to a Book and validity window.

use vimbai_store::{read::refused, StoreError};

use crate::{
    cryptographic_policy::{hashing_requirements, provider_requirements},
    key_policy::security_domains::KeyDomain,
    offline_security::time::trusted_time_contract::TrustedTimeWindow,
};

use super::lifecycle::revocation_requirements;

pub struct OfflineVerificationKey {
    book: KeyDomain,
    spki_der: Vec<u8>,
    key_id: String,
    not_before: u64,
    expires_at: u64,
}

impl OfflineVerificationKey {
    /// Import a deployment-pinned public key. The caller binds the key's purpose and device identity.
    pub fn from_provider(
        domain: KeyDomain,
        spki_der: Vec<u8>,
        not_before: u64,
        verify_until: u64,
        revoked_at: Option<u64>,
    ) -> Result<Self, StoreError> {
        if not_before >= verify_until {
            return Err(refused("invalid offline verification key lifetime"));
        }
        let key = provider_requirements::verification_key(&spki_der)?;
        Ok(Self {
            book: domain,
            spki_der,
            key_id: hashing_requirements::public_key_id(&key),
            not_before,
            expires_at: revocation_requirements::cap_deadline(verify_until, revoked_at),
        })
    }

    pub fn require_current(
        &self,
        domain: &KeyDomain,
        time: TrustedTimeWindow,
    ) -> Result<&[u8], StoreError> {
        if &self.book != domain
            || self.not_before > time.earliest()
            || self.expires_at <= time.latest()
        {
            return Err(StoreError::Forbidden(
                "offline verification key is outside the admitted scope or lifetime".into(),
            ));
        }
        Ok(&self.spki_der)
    }

    /// Pinned key identity material for separation checks independent of lifetime.
    pub fn public_spki(&self) -> &[u8] {
        &self.spki_der
    }

    pub fn id(&self) -> &str {
        &self.key_id
    }
    pub fn expires_at(&self) -> u64 {
        self.expires_at
    }
}
