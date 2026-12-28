//! The country or territory meant.

use std::fmt;

use super::areas;
use crate::CurrencyError;

/// Two capital letters, as in ISO 3166. It only points at a place; what the place is and who governs it is not decided here.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct JurisdictionReference([u8; 2]);

impl JurisdictionReference {
    pub fn read(text: &str) -> Result<Self, CurrencyError> {
        match text.trim().as_bytes() {
            [one, two] if one.is_ascii_alphabetic() && two.is_ascii_alphabetic() => {
                Ok(Self([one.to_ascii_uppercase(), two.to_ascii_uppercase()]))
            }
            _ => Err(CurrencyError::InvalidIdentifier(format!("{text:?}"))),
        }
    }

    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.0).unwrap_or_default()
    }

    /// Its name in English, when it is known here.
    pub fn name(&self) -> Option<&'static str> {
        areas::name_of(self.as_str())
    }
}

impl fmt::Display for JurisdictionReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_is_two_letters_and_a_place_nobody_named_has_no_name() {
        let zimbabwe = JurisdictionReference::read(" zw ").expect("a place");
        assert_eq!(
            (zimbabwe.as_str(), zimbabwe.name()),
            ("ZW", Some("Zimbabwe"))
        );
        assert_eq!(
            JurisdictionReference::read("QQ").expect("a place").name(),
            None
        );
        for wrong in ["", "Z", "ZWE", "Z1", "é"] {
            assert!(JurisdictionReference::read(wrong).is_err(), "{wrong}");
        }
    }
}
