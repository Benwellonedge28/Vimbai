//! The network a digital currency lives on.

use std::fmt;

use crate::CurrencyError;

/// Small letters, digits and hyphens, such as `bitcoin` or `polygon-pos`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NetworkReference(String);

impl NetworkReference {
    pub fn read(text: &str) -> Result<Self, CurrencyError> {
        let name = text.trim().to_ascii_lowercase();
        let fits = (2..=16).contains(&name.len())
            && !name.starts_with('-')
            && !name.ends_with('-')
            && name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-');
        if fits {
            Ok(Self(name))
        } else {
            Err(CurrencyError::InvalidIdentifier(format!("{text:?}")))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for NetworkReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
