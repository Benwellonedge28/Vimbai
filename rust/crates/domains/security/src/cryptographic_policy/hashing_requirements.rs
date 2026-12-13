//! Stable digests for trusted public keys and signed document revisions.

use p256::ecdsa::VerifyingKey;
use vimbai_common::hash::sha256_hex;

pub(crate) fn public_key_id(key: &VerifyingKey) -> String {
    sha256_hex(key.to_encoded_point(true).as_bytes())
}

pub(crate) fn signed_payload_revision(payload: &str) -> String {
    sha256_hex(payload.as_bytes())
}
