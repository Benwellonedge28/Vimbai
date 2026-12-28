//! Two letters, as a person types them.

use crate::identity::{CodeScheme, ExternalIdentifier};
use crate::JurisdictionError;

/// ` zw ` becomes `ZW` in the list of two-letter codes. Anything that is not two letters is refused, so `ZWE` or `Z1` never becomes a
/// place by being cut short.
pub fn read_alpha2(text: &str) -> Result<ExternalIdentifier, JurisdictionError> {
    match text.trim().as_bytes() {
        [one, two] if one.is_ascii_alphabetic() && two.is_ascii_alphabetic() => {
            let code = [one.to_ascii_uppercase(), two.to_ascii_uppercase()];
            ExternalIdentifier::new(
                CodeScheme::alpha2(),
                std::str::from_utf8(&code).unwrap_or_default(),
            )
        }
        _ => Err(JurisdictionError::unreadable("a code of two letters", text)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_letters_in_any_case_and_nothing_else() {
        assert_eq!(read_alpha2(" zw ").expect("a code").value(), "ZW");
        for wrong in ["", "Z", "ZWE", "Z1", "é", "z w"] {
            assert!(read_alpha2(wrong).is_err(), "{wrong:?}");
        }
    }
}
