//! Whole numbers as text. In JSON many readers turn a number above 9007199254740991 into another one, so it is sent as text.

use crate::errors::{CommonError, ConversionError, RepresentationError};

pub fn write_integer(value: i128) -> String {
    value.to_string()
}

/// Digits with at most a minus in front: no plus, no zero that could be left out, no `-0`.
pub fn read_integer(text: &str) -> Result<i128, CommonError> {
    let digits = text.strip_prefix('-').unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(RepresentationError::Malformed.into());
    }
    if (digits.len() > 1 && digits.starts_with('0')) || text == "-0" {
        return Err(RepresentationError::NonCanonical.into());
    }
    let value = text.parse();
    value.map_err(|_| ConversionError::Unrepresentable.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_whole_number_has_one_form_and_keeps_every_digit() {
        for value in [0, -1, 9_007_199_254_740_993, i128::MAX, i128::MIN] {
            assert_eq!(read_integer(&write_integer(value)), Ok(value));
        }
        for wrong in ["007", "-0", "-01", "00"] {
            let refused = Err(RepresentationError::NonCanonical.into());
            assert_eq!(read_integer(wrong), refused, "{wrong}");
        }
        for wrong in ["", "-", "+1", "1.0", "1e3", " 1", "--1", "١"] {
            let refused = Err(RepresentationError::Malformed.into());
            assert_eq!(read_integer(wrong), refused, "{wrong}");
        }
        assert_eq!(
            read_integer(&"9".repeat(40)),
            Err(ConversionError::Unrepresentable.into())
        );
    }
}
