//! The algorithm and format a commitment was made under, together. Each pairing is named once; a history that names an unknown pairing
//! is refused, never verified under a guess.

use crate::canonicalisation::version::FormatVersion;
use crate::foundation::errors::LedgerError;
use crate::integrity::algorithm_reference::Algorithm;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IntegrityVersion {
    pub format: FormatVersion,
    pub algorithm: Algorithm,
}

impl IntegrityVersion {
    pub const CURRENT: Self = Self {
        format: FormatVersion::One,
        algorithm: Algorithm::Sha256,
    };

    /// `format/algorithm`, such as `1/sha-256`.
    pub fn name(self) -> String {
        format!("{}/{}", self.format.name(), self.algorithm.name())
    }

    pub fn read(text: &str) -> Result<Self, LedgerError> {
        let (format, algorithm) = text
            .split_once('/')
            .ok_or_else(|| LedgerError::UnsupportedVersion(text.to_owned()))?;
        Ok(Self {
            format: FormatVersion::read(format)?,
            algorithm: Algorithm::read(algorithm)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_current_pairing_reads_back_and_an_unknown_one_is_refused() {
        assert_eq!(
            IntegrityVersion::read(&IntegrityVersion::CURRENT.name()),
            Ok(IntegrityVersion::CURRENT)
        );
        assert!(IntegrityVersion::read("1/md5").is_err());
        assert!(IntegrityVersion::read("2/sha-256").is_err());
        assert!(IntegrityVersion::read("1").is_err());
    }
}
