//! A digest and the algorithm that made it.

use std::fmt;

use serde::{Deserialize, Serialize};

use super::{read_digest, DigestAlgorithm};
use crate::encoding::binary::encode_hex;
use crate::errors::{CommonError, RepresentationError};

/// Written as `sha256:` and 64 lower-case digits. A digest somebody hands over is a claim, until the bytes themselves are hashed.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Digest {
    algorithm: DigestAlgorithm,
    bytes: Vec<u8>,
}

impl Digest {
    pub fn new(algorithm: DigestAlgorithm, bytes: &[u8]) -> Result<Self, RepresentationError> {
        if bytes.len() != algorithm.length() {
            return Err(RepresentationError::Malformed);
        }
        Ok(Digest {
            algorithm,
            bytes: bytes.to_vec(),
        })
    }

    pub(in crate::cryptography) fn of_sha256(bytes: [u8; 32]) -> Self {
        Digest {
            algorithm: DigestAlgorithm::Sha256,
            bytes: bytes.to_vec(),
        }
    }

    pub fn algorithm(&self) -> DigestAlgorithm {
        self.algorithm
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The digits alone, as older records keep them.
    pub fn hex(&self) -> String {
        encode_hex(&self.bytes)
    }
}

impl fmt::Display for Digest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.algorithm.name(), self.hex())
    }
}

impl From<Digest> for String {
    fn from(digest: Digest) -> Self {
        digest.to_string()
    }
}

impl TryFrom<String> for Digest {
    type Error = CommonError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        read_digest(&text)
    }
}
