//! Authoritative authentication intervals with an exclusive expiry boundary.

use super::errors::SecurityError;

#[derive(Clone, Copy)]
pub(crate) struct CredentialValidity {
    observed_at: i64,
    expires_at: i64,
}

impl CredentialValidity {
    pub(crate) fn new(observed_at: i64, expires_at: i64) -> Result<Self, SecurityError> {
        let validity = Self {
            observed_at,
            expires_at,
        };
        validity.require_current(observed_at)?;
        Ok(validity)
    }

    pub(crate) fn expires_at(self) -> i64 {
        self.expires_at
    }

    pub(crate) fn require_current(self, now: i64) -> Result<(), SecurityError> {
        if (self.observed_at..self.expires_at).contains(&now) {
            Ok(())
        } else {
            Err(SecurityError::AuthenticationExpired)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credential_admission_includes_observation_and_excludes_expiry() {
        assert!(CredentialValidity::new(10, 10).is_err());
        let validity = CredentialValidity::new(10, 20).unwrap();
        assert!(validity.require_current(9).is_err());
        assert!(validity.require_current(10).is_ok());
        assert!(validity.require_current(19).is_ok());
        assert!(validity.require_current(20).is_err());
    }
}
