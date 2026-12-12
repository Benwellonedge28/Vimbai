//! Import a custodian from the operator trust configuration.

use p256::ecdsa::VerifyingKey;
use serde_json::{json, Value};
use vimbai_store::{read::refused, StoreError};

use crate::{
    cryptographic_policy::{hashing_requirements, provider_requirements},
    foundation::validation::identifier,
    key_policy::lifecycle::revocation_requirements,
};

pub struct Custodian {
    pub(super) identity: String,
    pub(super) key_id: String,
    pub(super) key: VerifyingKey,
    not_before: u64,
    verify_until: u64,
    revoked_at: Option<u64>,
}

impl Custodian {
    pub fn from_provider(
        identity: String,
        spki_der: &[u8],
        not_before: u64,
        verify_until: u64,
        revoked_at: Option<u64>,
    ) -> Result<Self, StoreError> {
        identifier(&identity).map_err(|error| refused(error.code()))?;
        if not_before >= verify_until {
            return Err(refused("security.custody.invalid_custodian_window"));
        }
        let key = provider_requirements::verification_key(spki_der)?;
        let key_id = hashing_requirements::public_key_id(&key);
        Ok(Self {
            identity,
            key_id,
            key,
            not_before,
            verify_until,
            revoked_at,
        })
    }

    pub(super) fn window(&self, issued: u64, now: u64) -> Result<u64, StoreError> {
        let until = revocation_requirements::cap_deadline(self.verify_until, self.revoked_at);
        if issued < self.not_before || issued > now || now >= until {
            return Err(StoreError::Forbidden(
                "security.custody.custodian_not_current".into(),
            ));
        }
        Ok(until)
    }

    pub(super) fn binding(&self) -> Value {
        json!([
            self.identity,
            self.key_id,
            self.not_before,
            self.verify_until,
            self.revoked_at
        ])
    }
}
