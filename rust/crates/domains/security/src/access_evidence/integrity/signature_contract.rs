//! Server attestations of committed Book policy approvals.
#![forbid(unsafe_code)]

use std::{fs::File, io::Read, path::Path};

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use p256::{
    ecdsa::{signature::Signer, Signature, SigningKey, VerifyingKey},
    elliptic_curve::zeroize::Zeroizing,
    pkcs8::DecodePrivateKey,
};
use serde_json::{json, Value};
use vimbai_common::hash::sha256_hex;
use vimbai_store::StoreError;

use crate::cryptographic_policy::{
    algorithm_policy, domain_separation::DocumentPurpose, hashing_requirements,
};

pub(crate) const RECEIPT_KIND: &str = DocumentPurpose::ApprovalReceipt.kind();
pub use super::verification::verify_receipt;

const MAX_KEY_BYTES: u64 = 4096;

/// A configured Book receipt key, separate from the identity token key.
pub struct ApprovalSigner(SigningKey);

impl ApprovalSigner {
    /// Use PKCS#8 DER key material supplied by the operator.
    pub fn from_file(path: &Path) -> Result<Self, StoreError> {
        Self::from_reader(File::open(path).map_err(|_| signer_unavailable())?)
    }

    pub(crate) fn from_reader(input: impl Read) -> Result<Self, StoreError> {
        let mut bytes = Zeroizing::new(Vec::new());
        input
            .take(MAX_KEY_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| signer_unavailable())?;
        if bytes.len() as u64 > MAX_KEY_BYTES {
            return Err(signer_unavailable());
        }
        SigningKey::from_pkcs8_der(&bytes)
            .map(Self)
            .map_err(|_| signer_unavailable())
    }

    /// Bind the exact document bytes to the Book key.
    pub(crate) fn sign(&self, document: &Value) -> Result<Value, StoreError> {
        self.sign_for(
            self.0.verifying_key(),
            DocumentPurpose::ApprovalReceipt,
            document,
        )
    }

    pub(crate) fn matches_key(&self, expected: &VerifyingKey) -> bool {
        self.0.verifying_key().to_encoded_point(true) == expected.to_encoded_point(true)
    }

    pub(crate) fn sign_for(
        &self,
        expected: &VerifyingKey,
        purpose: DocumentPurpose,
        document: &Value,
    ) -> Result<Value, StoreError> {
        if !self.matches_key(expected) || document["kind"].as_str() != Some(purpose.kind()) {
            return Err(signer_unavailable());
        }
        let algorithm = algorithm_policy::required_signature(purpose).wire_name();
        let payload = document.to_string();
        let signature: Signature = self
            .0
            .try_sign(payload.as_bytes())
            .map_err(|_| signer_unavailable())?;
        let signature = signature.normalize_s().unwrap_or(signature);
        Ok(json!({
            "algorithm": algorithm,
            "key_id": hashing_requirements::public_key_id(self.0.verifying_key()),
            "payload": payload,
            "signature": URL_SAFE_NO_PAD.encode(signature.to_bytes()),
        }))
    }

    #[cfg(test)]
    pub(crate) fn fixture() -> Self {
        Self(SigningKey::from_slice(&[42; 32]).expect("a synthetic test key"))
    }
}

fn signer_unavailable() -> StoreError {
    StoreError::Graph("policy receipt signing key is unavailable".into())
}

/// Path component for a Book's configured signing key.
pub fn key_filename(book_id: &str) -> String {
    format!("{}.pk8", sha256_hex(book_id.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use p256::pkcs8::EncodePublicKey;

    #[test]
    fn verify_requires_the_pinned_key_and_unchanged_payload() {
        let signer = ApprovalSigner::fixture();
        let public_key = signer.0.verifying_key().to_public_key_der().unwrap();
        let body = json!({"kind": RECEIPT_KIND, "book_id": "book-a", "quorum": 2});
        let receipt = signer.sign(&body).unwrap();
        assert_eq!(
            verify_receipt(public_key.as_bytes(), &receipt).unwrap(),
            body
        );
        assert_eq!(signer.sign(&body).unwrap(), receipt);
        let other = SigningKey::from_slice(&[43; 32]).unwrap();
        let wrong_key = other.verifying_key().to_public_key_der().unwrap();
        assert!(verify_receipt(wrong_key.as_bytes(), &receipt).is_err());
        let mut altered = receipt;
        altered["payload"] = json!(body.to_string().replace("book-a", "book-b"));
        assert!(verify_receipt(public_key.as_bytes(), &altered).is_err());
    }
}
