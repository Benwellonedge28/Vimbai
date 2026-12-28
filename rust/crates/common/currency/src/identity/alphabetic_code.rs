//! The letters written beside an amount, such as `USD`.

use std::fmt;

use crate::CurrencyError;

/// Two to twelve capital letters or digits. Codes of ISO 4217 have three letters; a money of one's own may have others.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AlphabeticCode(String);

impl AlphabeticCode {
    /// Spaces around it and small letters are accepted and put right. Nothing else is.
    pub fn read(text: &str) -> Result<Self, CurrencyError> {
        let code = text.trim().to_ascii_uppercase();
        let fits = (2..=12).contains(&code.len())
            && code
                .bytes()
                .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit());
        if fits {
            Ok(Self(code))
        } else {
            Err(CurrencyError::InvalidIdentifier(format!("{text:?}")))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for AlphabeticCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_is_put_in_capitals_and_nothing_else_is_guessed() {
        assert_eq!(
            AlphabeticCode::read(" usd ").expect("a code").as_str(),
            "USD"
        );
        for wrong in ["", "$", "U", "US D", "ÜSD", "ABCDEFGHIJKLM"] {
            assert!(AlphabeticCode::read(wrong).is_err(), "{wrong}");
        }
    }
}
