//! The digest algorithm a commitment was made with. Only SHA-256 is known; any other name is refused, so a weaker algorithm can never be
//! slipped in under a familiar-looking name.

use crate::foundation::errors::LedgerError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Algorithm {
    Sha256,
}

impl Algorithm {
    pub fn name(self) -> &'static str {
        match self {
            Self::Sha256 => "sha-256",
        }
    }

    pub fn read(text: &str) -> Result<Self, LedgerError> {
        match text {
            "sha-256" => Ok(Self::Sha256),
            other => Err(LedgerError::UnsupportedVersion(other.to_owned())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_sha_256_is_known_and_a_weaker_name_is_refused() {
        assert_eq!(Algorithm::read("sha-256").unwrap().name(), "sha-256");
        for wrong in ["md5", "sha-1", "SHA-256", "sha256", ""] {
            assert!(Algorithm::read(wrong).is_err(), "{wrong}");
        }
        assert_eq!(
            Algorithm::Sha256.name(),
            crate::canonicalisation::journal_encoding::ALGORITHM
        );
    }
}
