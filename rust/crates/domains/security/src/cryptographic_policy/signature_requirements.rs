//! Validate canonical signatures without reimplementing the cryptography.

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use p256::ecdsa::Signature;
use vimbai_store::{read::refused, StoreError};

pub(crate) fn decode_es256(encoded: &str) -> Result<Signature, StoreError> {
    let invalid = || refused("invalid security document signature");
    // Fixed by the ES256 wire format. Compare the size before decoding.
    const ENCODED_SIGNATURE_LEN: usize = 86;
    if encoded.len() != ENCODED_SIGNATURE_LEN {
        return Err(invalid());
    }
    let bytes = URL_SAFE_NO_PAD.decode(encoded).map_err(|_| invalid())?;
    let signature = Signature::from_slice(&bytes).map_err(|_| invalid())?;
    if signature.normalize_s().is_some() {
        return Err(invalid());
    }
    Ok(signature)
}
