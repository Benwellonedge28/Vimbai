//! Derive a single-record encryption key separate from the supplied master key.

use ring::{
    aead::{LessSafeKey, UnboundKey, AES_256_GCM},
    hkdf,
};
use vimbai_store::StoreError;

pub(crate) fn record_key(
    master: &[u8; 32],
    salt: &[u8; 32],
    context: &[u8],
) -> Result<LessSafeKey, StoreError> {
    let prk = hkdf::Salt::new(hkdf::HKDF_SHA256, salt).extract(master);
    let info = [b"vimbai.security-storage-key.v1".as_slice(), context];
    let material = prk
        .expand(&info, &AES_256_GCM)
        .map_err(|_| StoreError::Graph("security storage key derivation failed".into()))?;
    Ok(LessSafeKey::new(UnboundKey::from(material)))
}
