//! The identity of a place, which never changes.

use std::fmt;

use super::JurisdictionNamespace;
use crate::JurisdictionError;

/// `namespace/key`, such as `vimbai/zw`. The key is chosen once, when the place is first written down, and does not follow the
/// place's name or code afterwards: a renamed country, or a code given to another place, keeps the identity it had.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct JurisdictionId {
    namespace: JurisdictionNamespace,
    key: String,
}

impl JurisdictionId {
    pub fn new(namespace: JurisdictionNamespace, key: &str) -> Result<Self, JurisdictionError> {
        Ok(Self {
            namespace,
            key: super::key(key, "the key of a place")?,
        })
    }

    /// `vimbai/zw`.
    pub fn read(text: &str) -> Result<Self, JurisdictionError> {
        let wrong = || JurisdictionError::unreadable("the identity of a place", text);
        let (namespace, key) = text.trim().split_once('/').ok_or_else(wrong)?;
        Self::new(
            JurisdictionNamespace::new(namespace).map_err(|_| wrong())?,
            key,
        )
        .map_err(|_| wrong())
    }

    pub fn namespace(&self) -> &JurisdictionNamespace {
        &self.namespace
    }

    pub fn key(&self) -> &str {
        &self.key
    }
}

impl fmt::Display for JurisdictionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.namespace, self.key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_identity_reads_back_as_it_was_written() {
        let zimbabwe = JurisdictionId::read(" vimbai/zw ").expect("an identity");
        assert_eq!(
            (zimbabwe.namespace().as_str(), zimbabwe.key()),
            ("vimbai", "zw")
        );
        assert_eq!(zimbabwe.to_string(), "vimbai/zw");
        for wrong in [
            "",
            "zw",
            "vimbai/",
            "/zw",
            "vimbai/ZW",
            "vimbai/9z",
            "vimbai/z w",
        ] {
            assert!(JurisdictionId::read(wrong).is_err(), "{wrong}");
        }
    }
}
