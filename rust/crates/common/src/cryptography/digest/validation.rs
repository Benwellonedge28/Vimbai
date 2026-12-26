//! Reading a digest from text.

use super::{Digest, DigestAlgorithm};
use crate::encoding::binary::{decode_hex, HexCase};
use crate::errors::{CommonError, RepresentationError};

/// The algorithm, a colon and exactly as many lower-case digits as that algorithm gives. Digits without an algorithm are refused.
pub fn read_digest(text: &str) -> Result<Digest, CommonError> {
    let (name, digits) = text.split_once(':').ok_or(RepresentationError::Malformed)?;
    let algorithm = DigestAlgorithm::from_name(name)?;
    let bytes = decode_hex(digits, HexCase::Lower, algorithm.length())?;
    Ok(Digest::new(algorithm, &bytes)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::CompatibilityError;

    #[test]
    fn a_digest_is_read_only_with_its_algorithm_and_its_full_length() {
        let text = format!("sha256:{}", "0a".repeat(32));
        let digest = read_digest(&text).expect("a digest");
        assert_eq!(digest.to_string(), text);
        let json = serde_json::to_string(&digest).expect("written");
        assert_eq!(serde_json::from_str::<Digest>(&json).expect("read"), digest);
        for wrong in [
            "0a".repeat(32),
            "sha256:".to_string(),
            format!("sha256:{}", "0a".repeat(31)),
            format!("sha256:{}", "0a".repeat(33)),
            format!("sha256:{}", "0A".repeat(32)),
        ] {
            assert!(read_digest(&wrong).is_err(), "{wrong}");
        }
        for unknown in ["md5", "SHA256", "sha512"] {
            assert_eq!(
                read_digest(&format!("{unknown}:{}", "0a".repeat(32))),
                Err(CompatibilityError::UnsupportedCapability.into())
            );
        }
    }
}
