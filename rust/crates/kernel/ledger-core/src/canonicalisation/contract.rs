//! Canonical bytes with what they are: the format, the purpose and the Book. Only the encoder makes them.

use crate::canonicalisation::domain_separation::Purpose;
use crate::canonicalisation::version::FormatVersion;
use crate::foundation::scope::LedgerScope;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CanonicalBytes {
    bytes: Vec<u8>,
    version: FormatVersion,
    purpose: Purpose,
    scope: LedgerScope,
}

impl CanonicalBytes {
    pub(crate) fn new(
        bytes: Vec<u8>,
        version: FormatVersion,
        purpose: Purpose,
        scope: LedgerScope,
    ) -> Self {
        Self {
            bytes,
            version,
            purpose,
            scope,
        }
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn version(&self) -> FormatVersion {
        self.version
    }

    pub fn purpose(&self) -> Purpose {
        self.purpose
    }

    pub fn scope(&self) -> &LedgerScope {
        &self.scope
    }
}
