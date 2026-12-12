//! Reject unsupported or unexpected suites without negotiating down.

use vimbai_store::{read::refused, StoreError};

use super::{KeyEstablishment, SignatureSuite};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Suite {
    pub establishment: KeyEstablishment,
    pub signature: SignatureSuite,
}

/// The trusted host registers exact combinations its approved providers implement.
/// The values must be obtained independently of peer offers and document headers.
pub struct ProviderSuites<'a>(&'a [Suite]);

impl<'a> ProviderSuites<'a> {
    pub fn from_trusted_configuration(suites: &'a [Suite]) -> Self {
        Self(suites)
    }

    pub fn require(&self, expected: Suite, observed: Suite) -> Result<(), StoreError> {
        if !self.0.contains(&expected) {
            return Err(refused("security.crypto.configured_suite_unavailable"));
        }
        if expected != observed {
            return Err(refused("security.crypto.unexpected_suite"));
        }
        Ok(())
    }
}
