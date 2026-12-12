//! Public half of a configured policy publication key.

use p256::ecdsa::VerifyingKey;
use vimbai_store::StoreError;

use crate::cryptographic_policy::{hashing_requirements, provider_requirements};

use super::lifecycle::{
    archival_requirements, generation_requirements::KeyLifetime, revocation_requirements,
};

pub struct PublicationKey {
    id: String,
    key: VerifyingKey,
    lifetime: KeyLifetime,
    revoked_at: Option<u64>,
}

impl PublicationKey {
    /// The host imports this public key from its independent trust configuration.
    pub fn from_spki(
        spki_der: &[u8],
        lifetime: KeyLifetime,
        revoked_at: Option<u64>,
    ) -> Result<Self, StoreError> {
        lifetime.validate()?;
        let key = provider_requirements::verification_key(spki_der)?;
        Ok(Self {
            id: hashing_requirements::public_key_id(&key),
            key,
            lifetime,
            revoked_at,
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn lifetime(&self) -> KeyLifetime {
        self.lifetime
    }

    pub(crate) fn verifying_key(&self) -> &VerifyingKey {
        &self.key
    }

    pub(crate) fn may_verify_at(&self, now: u64) -> bool {
        self.lifetime.not_before <= now && now < self.verification_deadline()
    }

    pub(crate) fn may_verify(&self, effective_at: u64, now: u64) -> bool {
        revocation_requirements::permits_use(self.revoked_at, now)
            && archival_requirements::may_verify(self.lifetime, effective_at, now)
    }

    pub(crate) fn publication_deadline(&self) -> u64 {
        revocation_requirements::cap_deadline(self.lifetime.publish_until, self.revoked_at)
    }

    pub(crate) fn verification_deadline(&self) -> u64 {
        revocation_requirements::cap_deadline(self.lifetime.verify_until, self.revoked_at)
    }
}
