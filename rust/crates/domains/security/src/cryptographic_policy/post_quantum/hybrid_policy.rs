//! Require all signature components of the selected suite over the same bytes.

use vimbai_store::{read::refused, StoreError};

use super::{PostQuantumSignature, SignatureSuite};

/// Calls to the trusted provider use independently bound keys for this payload's purpose.
/// The provider must resolve the keys from its trusted state.
pub trait SignatureVerifier {
    fn verify_es256(&self, payload: &[u8], signature: &[u8]) -> Result<(), StoreError>;
    fn verify_post_quantum(
        &self,
        algorithm: PostQuantumSignature,
        payload: &[u8],
        signature: &[u8],
    ) -> Result<(), StoreError>;
}

pub struct SignatureParts<'a> {
    pub es256: Option<&'a [u8]>,
    pub post_quantum: Option<&'a [u8]>,
}

pub fn verify_required(
    suite: SignatureSuite,
    verifier: &impl SignatureVerifier,
    payload: &[u8],
    parts: SignatureParts<'_>,
) -> Result<(), StoreError> {
    let invalid = || refused("security.crypto.invalid_signature_components");
    match (suite, parts.es256, parts.post_quantum) {
        (SignatureSuite::Es256, Some(classical), None) if !classical.is_empty() => {
            verifier.verify_es256(payload, classical)
        }
        (SignatureSuite::PostQuantum { algorithm }, None, Some(post_quantum))
            if !post_quantum.is_empty() =>
        {
            verifier.verify_post_quantum(algorithm, payload, post_quantum)
        }
        (SignatureSuite::HybridEs256 { algorithm }, Some(classical), Some(post_quantum))
            if !classical.is_empty() && !post_quantum.is_empty() =>
        {
            verifier.verify_es256(payload, classical)?;
            verifier.verify_post_quantum(algorithm, payload, post_quantum)
        }
        _ => Err(invalid()),
    }
}
