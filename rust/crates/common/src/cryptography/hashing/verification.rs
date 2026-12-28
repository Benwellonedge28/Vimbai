//! Checking bytes against the digest kept for them.

use super::sha256;
use crate::cryptography::digest::{Digest, DigestAlgorithm};
use crate::errors::ValidationError;

/// Hash the bytes again and compare. A match means they are the bytes that were hashed then, and nothing more: whoever could change
/// the bytes and the digest together would pass.
///
/// Not for comparing secrets, because the time it takes depends on where the first difference is.
pub fn verify_digest(expected: &Digest, bytes: &[u8]) -> Result<(), ValidationError> {
    let actual = match expected.algorithm() {
        DigestAlgorithm::Sha256 => sha256(bytes),
    };
    if actual == *expected {
        Ok(())
    } else {
        Err(ValidationError::Failed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_changed_byte_is_noticed() {
        let digest = sha256(b"record");
        assert_eq!(verify_digest(&digest, b"record"), Ok(()));
        for changed in [&b"record "[..], b"Record", b""] {
            assert_eq!(
                verify_digest(&digest, changed),
                Err(ValidationError::Failed)
            );
        }
    }
}
