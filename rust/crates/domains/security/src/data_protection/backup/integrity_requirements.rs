//! Seal and authenticate an archive under a key derived for its exact Book and archive ID.

use std::num::NonZeroUsize;

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use p256::elliptic_curve::zeroize::Zeroizing;
use ring::aead::{Aad, Nonce};
use serde::{Deserialize, Serialize};
use serde_json::json;
use vimbai_store::{read::refused, StoreError};

use crate::{
    cryptographic_policy::{
        encryption_requirements::{require_storage_suite, STORAGE_SUITE},
        key_derivation_requirements::record_key,
        randomness_requirements::record_salt,
    },
    foundation::validation::identifier,
};

use super::{encryption_requirements::BookBackupKey, manifest_requirements::ARCHIVE_KIND};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    suite: String,
    key_id: String,
    salt: [u8; 32],
    ciphertext: String,
}

fn binding(key: &BookBackupKey, archive: &str) -> Result<Vec<u8>, StoreError> {
    identifier(archive).map_err(|error| refused(error.code()))?;
    Ok(json!([
        ARCHIVE_KIND,
        key.domain.book_id(),
        key.domain.organisation_id(),
        &key.id,
        archive
    ])
    .to_string()
    .into_bytes())
}

pub(super) fn seal(
    key: &BookBackupKey,
    archive: &str,
    mut data: Zeroizing<Vec<u8>>,
    budget: NonZeroUsize,
) -> Result<String, StoreError> {
    let invalid = || refused("ledger archive exceeds its byte budget");
    if data.len() > budget.get() {
        return Err(invalid());
    }
    let context = binding(key, archive)?;
    let salt = record_salt()?;
    let derived = record_key(&key.material, &salt, &context)?;
    derived
        .seal_in_place_append_tag(
            Nonce::assume_unique_for_key([0; 12]),
            Aad::from(&context),
            &mut *data,
        )
        .map_err(|_| StoreError::Graph("ledger recovery archive could not be sealed".into()))?;
    let encoded = serde_json::to_string(&Envelope {
        suite: STORAGE_SUITE.to_owned(),
        key_id: key.id.clone(),
        salt,
        ciphertext: URL_SAFE_NO_PAD.encode(&*data),
    })
    .map_err(|_| StoreError::Graph("ledger recovery archive could not be encoded".into()))?;
    if encoded.len() > budget.get() {
        return Err(invalid());
    }
    Ok(encoded)
}

pub(super) fn open(
    key: &BookBackupKey,
    archive: &str,
    encoded: &str,
    budget: NonZeroUsize,
) -> Result<Zeroizing<Vec<u8>>, StoreError> {
    if encoded.len() > budget.get() {
        return Err(refused("ledger archive exceeds its byte budget"));
    }
    let invalid = || refused("ledger recovery archive could not be authenticated");
    let envelope: Envelope = serde_json::from_str(encoded).map_err(|_| invalid())?;
    require_storage_suite(&envelope.suite)?;
    if key.id != envelope.key_id {
        return Err(invalid());
    }
    let context = binding(key, archive)?;
    let derived = record_key(&key.material, &envelope.salt, &context)?;
    let mut payload = Zeroizing::new(
        URL_SAFE_NO_PAD
            .decode(envelope.ciphertext)
            .map_err(|_| invalid())?,
    );
    let size = derived
        .open_in_place(
            Nonce::assume_unique_for_key([0; 12]),
            Aad::from(&context),
            &mut payload,
        )
        .map_err(|_| invalid())?
        .len();
    payload.truncate(size);
    Ok(payload)
}
