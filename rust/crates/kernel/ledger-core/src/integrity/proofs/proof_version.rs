//! The version a proof was made under. No proof format is built yet, so every version is refused rather than any proof being accepted.

use crate::foundation::errors::LedgerError;

pub const SUPPORTED: [u32; 0] = [];

pub fn supported(version: u32) -> Result<u32, LedgerError> {
    if SUPPORTED.contains(&version) {
        Ok(version)
    } else {
        Err(LedgerError::UnsupportedVersion(format!("proof {version}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_no_proof_format_built_every_proof_version_is_refused() {
        assert!(supported(1).is_err());
        assert!(supported(0).is_err());
    }
}
