//! The identity of a scheme.

use std::fmt;

use super::NamespaceId;
use crate::ClassificationError;

/// `namespace/key`, such as `un/isic` or `book.b1/account-groups`. It does not change when the scheme is renamed.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SchemeId {
    namespace: NamespaceId,
    key: String,
}

impl SchemeId {
    pub fn new(namespace: NamespaceId, key: &str) -> Result<Self, ClassificationError> {
        Ok(Self {
            namespace,
            key: super::key(key, "the key of a scheme")?,
        })
    }

    pub fn read(text: &str) -> Result<Self, ClassificationError> {
        let wrong = || ClassificationError::unreadable("the identity of a scheme", text);
        let (namespace, key) = text.trim().split_once('/').ok_or_else(wrong)?;
        Self::new(NamespaceId::new(namespace).map_err(|_| wrong())?, key).map_err(|_| wrong())
    }

    pub fn namespace(&self) -> &NamespaceId {
        &self.namespace
    }

    pub fn key(&self) -> &str {
        &self.key
    }
}

impl fmt::Display for SchemeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.namespace, self.key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scheme_identity_reads_back_as_written() {
        let one = SchemeId::read("book.b1/account-groups").expect("an identity");
        assert!(one.namespace().is_book());
        assert_eq!(one.to_string(), "book.b1/account-groups");
        for wrong in ["", "isic", "un/", "un/ISIC", "un/is ic"] {
            assert!(SchemeId::read(wrong).is_err(), "{wrong}");
        }
    }
}
