//! The group that keeps the money.

use std::fmt;

use crate::CurrencyError;

/// Written as words with hyphens: "Harare Traders" is `harare-traders`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CommunityReference(String);

impl CommunityReference {
    /// Only letters without accents, digits, spaces and hyphens. Anything else is refused, so that two groups never become one.
    pub fn read(text: &str) -> Result<Self, CurrencyError> {
        let words: Vec<&str> = text
            .split(|one: char| one.is_whitespace() || one == '-')
            .filter(|word| !word.is_empty())
            .collect();
        let name = words.join("-").to_ascii_lowercase();
        let fits = (2..=48).contains(&name.len())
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

impl fmt::Display for CommunityReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
