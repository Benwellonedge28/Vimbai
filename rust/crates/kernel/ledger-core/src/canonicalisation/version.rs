//! The formats the ledger knows. An unknown one is an error, never "the latest".

use crate::foundation::errors::LedgerError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatVersion {
    /// Compact JSON with six-place amount strings, as every entry written before format 1.
    LegacyJsonExact,
    /// The same, older, with amounts as JSON numbers.
    LegacyJsonFloat,
    /// Framed fields with explicit lengths, committing the Book, currency, dimensions and line identity.
    One,
}

impl FormatVersion {
    pub fn name(self) -> &'static str {
        match self {
            Self::LegacyJsonExact => "legacy-json-exact",
            Self::LegacyJsonFloat => "legacy-json-float",
            Self::One => "1",
        }
    }

    pub fn read(text: &str) -> Result<Self, LedgerError> {
        match text {
            "legacy-json-exact" => Ok(Self::LegacyJsonExact),
            "legacy-json-float" => Ok(Self::LegacyJsonFloat),
            "1" => Ok(Self::One),
            other => Err(LedgerError::UnsupportedVersion(other.to_owned())),
        }
    }
}
