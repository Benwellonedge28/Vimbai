//! Shared signed envelope fixture, independent of policy lifecycle setup.

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use p256::ecdsa::{signature::Signer, Signature, SigningKey};
use serde_json::{json, Value};

pub(crate) fn envelope(key: &SigningKey, payload: Value) -> String {
    let payload = payload.to_string();
    let signature: Signature = key.sign(payload.as_bytes());
    let signature = signature.normalize_s().unwrap_or(signature);
    let key_id =
        vimbai_common::hash::sha256_hex(key.verifying_key().to_encoded_point(true).as_bytes());
    json!({
        "algorithm": "ES256", "key_id": key_id, "payload": payload,
        "signature": URL_SAFE_NO_PAD.encode(signature.to_bytes()),
    })
    .to_string()
}
