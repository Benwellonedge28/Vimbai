//! The language of a name.

use std::fmt;

use crate::CurrencyError;

/// A language such as `fr`, or the language of one country such as `fr-CA`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LanguageReference(String);

impl LanguageReference {
    pub const ENGLISH: &'static str = "en";

    /// `fr_ca` and `FR-ca` are read as `fr-CA`.
    pub fn read(text: &str) -> Result<Self, CurrencyError> {
        let wrong = || CurrencyError::InvalidIdentifier(format!("{text:?}"));
        let said = text.trim().replace('_', "-");
        let letters = |part: &str, sizes: std::ops::RangeInclusive<usize>| {
            sizes.contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_alphabetic())
        };
        match said.split_once('-') {
            None if letters(&said, 2..=3) => Ok(Self(said.to_ascii_lowercase())),
            Some((language, country)) if letters(language, 2..=3) && letters(country, 2..=2) => {
                Ok(Self(format!(
                    "{}-{}",
                    language.to_ascii_lowercase(),
                    country.to_ascii_uppercase()
                )))
            }
            _ => Err(wrong()),
        }
    }

    /// The language without the country: `fr` for `fr-CA`.
    pub fn language(&self) -> &str {
        self.0.split('-').next().unwrap_or(&self.0)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for LanguageReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_language_is_read_however_it_is_written() {
        let read = |text: &str| LanguageReference::read(text).map(|one| one.to_string());
        assert_eq!(read("FR_ca"), Ok("fr-CA".into()));
        assert_eq!(read(" pt "), Ok("pt".into()));
        for wrong in ["", "f", "french", "fr-", "fr-CAN", "12"] {
            assert!(read(wrong).is_err(), "{wrong}");
        }
    }
}
