//! Decode a public key using the existing P-256 provider.

use p256::{ecdsa::VerifyingKey, pkcs8::DecodePublicKey};
use vimbai_store::{read::refused, StoreError};

pub(crate) fn verification_key(spki_der: &[u8]) -> Result<VerifyingKey, StoreError> {
    VerifyingKey::from_public_key_der(spki_der)
        .map_err(|_| refused("invalid security verification key"))
}
