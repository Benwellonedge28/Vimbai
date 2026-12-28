//! The identity of a body that governs, taxes, judges or supervises somewhere.

use std::fmt;

use super::JurisdictionNamespace;
use crate::JurisdictionError;

/// `namespace/key`, like a place. A body that is renamed keeps it; one that takes over from another has its own.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AuthorityId {
    namespace: JurisdictionNamespace,
    key: String,
}

impl AuthorityId {
    pub fn read(text: &str) -> Result<Self, JurisdictionError> {
        let wrong = || JurisdictionError::unreadable("the identity of an authority", text);
        let (namespace, key) = text.trim().split_once('/').ok_or_else(wrong)?;
        Ok(Self {
            namespace: JurisdictionNamespace::new(namespace).map_err(|_| wrong())?,
            key: super::key(key, "the identity of an authority").map_err(|_| wrong())?,
        })
    }

    pub fn namespace(&self) -> &JurisdictionNamespace {
        &self.namespace
    }
}

impl fmt::Display for AuthorityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.namespace, self.key)
    }
}
