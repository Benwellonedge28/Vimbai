//! The permanent identity of a unit.

use std::fmt;

use vimbai_common::foundation::Name;

use crate::UnitError;

/// Who defines the unit and its name there, such as `imperial/gallon`. It does not depend on a language or a sign.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UnitId {
    namespace: String,
    key: String,
}

impl UnitId {
    pub fn new(namespace: &str, key: &str) -> Result<Self, UnitError> {
        let read = |text: &str| {
            Name::new(text)
                .map(|name| name.as_str().to_owned())
                .map_err(|_| UnitError::InvalidIdentifier(format!("{namespace}/{key}")))
        };
        Ok(Self {
            namespace: read(namespace)?,
            key: read(key)?,
        })
    }

    pub fn parse(text: &str) -> Result<Self, UnitError> {
        let (namespace, key) = text
            .split_once('/')
            .ok_or_else(|| UnitError::InvalidIdentifier(format!("{text:?}")))?;
        Self::new(namespace, key)
    }

    pub fn namespace(&self) -> &str {
        &self.namespace
    }

    pub fn key(&self) -> &str {
        &self.key
    }
}

impl fmt::Display for UnitId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.namespace, self.key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_name_elsewhere_is_another_unit() {
        let one = UnitId::parse("imperial/gallon").expect("an identity");
        let other = UnitId::parse("us_customary/gallon").expect("an identity");
        assert_ne!(one, other);
        assert_eq!((one.namespace(), one.key()), ("imperial", "gallon"));
        assert_eq!(one.to_string(), "imperial/gallon");
        for wrong in ["gallon", "imperial/", "/gallon", "Imperial/gallon", "a/b c"] {
            assert!(UnitId::parse(wrong).is_err(), "{wrong}");
        }
    }
}
