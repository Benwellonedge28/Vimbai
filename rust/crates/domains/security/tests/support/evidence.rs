use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use p256::ecdsa::{signature::Signer, Signature, SigningKey};
use serde_json::{json, Value};
use vimbai_common::hash::sha256_hex;

pub fn public_key_id(key: &SigningKey) -> String {
    sha256_hex(key.verifying_key().to_encoded_point(true).as_bytes())
}

pub fn sign_document(key: &SigningKey, document: &Value) -> (String, String) {
    let payload = document.to_string();
    let signature: Signature = key.sign(payload.as_bytes());
    let signature = signature.normalize_s().unwrap_or(signature);
    let digest = sha256_hex(payload.as_bytes());
    (
        json!({
            "algorithm": "ES256", "key_id": public_key_id(key), "payload": payload,
            "signature": URL_SAFE_NO_PAD.encode(signature.to_bytes()),
        })
        .to_string(),
        digest,
    )
}
