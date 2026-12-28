//! Which way of making a digest.

use crate::errors::CompatibilityError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DigestAlgorithm {
    Sha256,
}

impl DigestAlgorithm {
    pub fn name(self) -> &'static str {
        match self {
            DigestAlgorithm::Sha256 => "sha256",
        }
    }

    /// Only the exact name. Another one is unsupported; there is no default.
    pub fn from_name(name: &str) -> Result<Self, CompatibilityError> {
        match name {
            "sha256" => Ok(DigestAlgorithm::Sha256),
            _ => Err(CompatibilityError::UnsupportedCapability),
        }
    }

    /// In bytes.
    pub fn length(self) -> usize {
        match self {
            DigestAlgorithm::Sha256 => 32,
        }
    }
}
