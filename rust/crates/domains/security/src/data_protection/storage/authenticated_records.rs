//! Authenticated encryption for durable provisional journal submissions.

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use p256::elliptic_curve::zeroize::Zeroizing;
use ring::aead::{Aad, Nonce};
use serde::{Deserialize, Serialize};
use vimbai_store::{read::refused, StoreError};

use crate::cryptographic_policy::{
    encryption_requirements::{require_storage_suite, STORAGE_SUITE},
    key_derivation_requirements::record_key,
    randomness_requirements::record_salt,
};

use super::{context_binding::StorageBinding, encryption_requirements::BookStorageKey};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    suite: String,
    key_id: String,
    salt: [u8; 32],
    ciphertext: String,
}

impl BookStorageKey {
    pub fn seal_offline_record(
        &self,
        binding: &StorageBinding<'_>,
        payload: &[u8],
    ) -> Result<String, StoreError> {
        self.require_domain(binding.domain)?;
        let context = binding.encoded(&self.key_id)?;
        let salt = record_salt()?;
        let key = record_key(&self.master, &salt, &context)?;
        let mut data = Zeroizing::new(payload.to_vec());
        // Each call derives a fresh single-use key from a random 256-bit salt.
        key.seal_in_place_append_tag(
            Nonce::assume_unique_for_key([0; 12]),
            Aad::from(&context),
            &mut *data,
        )
        .map_err(|_| StoreError::Graph("security record could not be sealed".into()))?;
        serde_json::to_string(&Envelope {
            suite: STORAGE_SUITE.to_owned(),
            key_id: self.key_id.clone(),
            salt,
            ciphertext: URL_SAFE_NO_PAD.encode(&*data),
        })
        .map_err(|_| StoreError::Graph("security record could not be encoded".into()))
    }

    pub fn open_offline_record(
        &self,
        binding: &StorageBinding<'_>,
        encoded: &str,
    ) -> Result<Zeroizing<Vec<u8>>, StoreError> {
        self.require_domain(binding.domain)?;
        let invalid = || refused("security record could not be authenticated");
        let envelope: Envelope = serde_json::from_str(encoded).map_err(|_| invalid())?;
        require_storage_suite(&envelope.suite)?;
        if envelope.key_id != self.key_id {
            return Err(invalid());
        }
        let context = binding.encoded(&self.key_id)?;
        let key = record_key(&self.master, &envelope.salt, &context)?;
        let mut data = Zeroizing::new(
            URL_SAFE_NO_PAD
                .decode(envelope.ciphertext)
                .map_err(|_| invalid())?,
        );
        let size = key
            .open_in_place(
                Nonce::assume_unique_for_key([0; 12]),
                Aad::from(&context),
                &mut data,
            )
            .map_err(|_| invalid())?
            .len();
        data.truncate(size);
        Ok(data)
    }
}
