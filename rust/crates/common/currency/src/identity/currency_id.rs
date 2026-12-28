//! The permanent identity of a currency.

use std::fmt;

use super::CurrencyNamespace;
use crate::CurrencyError;

/// A namespace and a key in it, written `iso4217/USD`. It is never given to another currency.
///
/// A code that was used twice gives two identities, such as `historical/ZWL.2009` and `historical/ZWL.2019`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CurrencyId {
    namespace: CurrencyNamespace,
    key: String,
}

impl CurrencyId {
    pub fn new(namespace: CurrencyNamespace, key: &str) -> Result<Self, CurrencyError> {
        let fits = (1..=64).contains(&key.len())
            && key
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'));
        if fits {
            Ok(Self {
                namespace,
                key: key.to_owned(),
            })
        } else {
            Err(CurrencyError::InvalidIdentifier(format!("{key:?}")))
        }
    }

    pub fn parse(text: &str) -> Result<Self, CurrencyError> {
        let (namespace, key) = text
            .split_once('/')
            .ok_or_else(|| CurrencyError::InvalidIdentifier(format!("{text:?}")))?;
        Self::new(CurrencyNamespace::new(namespace)?, key)
    }

    pub fn namespace(&self) -> &CurrencyNamespace {
        &self.namespace
    }

    pub fn key(&self) -> &str {
        &self.key
    }
}

impl fmt::Display for CurrencyId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.namespace, self.key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_key_elsewhere_is_another_currency() {
        let official = CurrencyId::parse("iso4217/USD").expect("an identity");
        let own = CurrencyId::parse("book/USD").expect("an identity");
        assert_ne!(official, own);
        assert_eq!(official.to_string(), "iso4217/USD");
        assert_eq!((own.namespace().as_str(), own.key()), ("book", "USD"));
        for wrong in ["USD", "iso4217/", "/USD", "iso4217/US D", "ISO/USD"] {
            assert!(CurrencyId::parse(wrong).is_err(), "{wrong}");
        }
    }
}
