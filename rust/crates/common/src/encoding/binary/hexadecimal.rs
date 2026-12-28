//! Two hexadecimal digits for each byte.

use crate::errors::{CommonError, RepresentationError, ValidationError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HexCase {
    Lower,
    /// Capitals are read too. For what other systems write.
    Any,
}

/// In lower case. Zero bytes at the front are written like any other.
pub fn encode_hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let digit = |half: u8| char::from(DIGITS[usize::from(half)]);
    bytes
        .iter()
        .flat_map(|byte| [digit(byte >> 4), digit(byte & 0xf)])
        .collect()
}

/// At most `longest` bytes, checked before anything is read. There may be no `0x` in front and no spaces.
pub fn decode_hex(text: &str, case: HexCase, longest: usize) -> Result<Vec<u8>, CommonError> {
    if text.len() / 2 > longest {
        return Err(ValidationError::OutOfRange.into());
    }
    if !text.len().is_multiple_of(2) {
        return Err(RepresentationError::Malformed.into());
    }
    let half = |digit: u8| match digit {
        b'0'..=b'9' => Ok(digit - b'0'),
        b'a'..=b'f' => Ok(digit - b'a' + 10),
        b'A'..=b'F' if case == HexCase::Any => Ok(digit - b'A' + 10),
        b'A'..=b'F' => Err(RepresentationError::NonCanonical),
        _ => Err(RepresentationError::Malformed),
    };
    let byte = |pair: &[u8; 2]| Ok(half(pair[0])? << 4 | half(pair[1])?);
    let (pairs, _) = text.as_bytes().as_chunks();
    pairs.iter().map(byte).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_byte_comes_back_and_zeros_in_front_stay() {
        let bytes: Vec<u8> = (0..=255).collect();
        let text = encode_hex(&bytes);
        assert!(text.starts_with("000102") && text.ends_with("feff"));
        assert_eq!(decode_hex(&text, HexCase::Lower, 256), Ok(bytes.clone()));
        let capitals = text.to_uppercase();
        assert_eq!(decode_hex(&capitals, HexCase::Any, 256), Ok(bytes));
        assert_eq!(
            decode_hex("FF", HexCase::Lower, 1),
            Err(RepresentationError::NonCanonical.into())
        );
    }

    #[test]
    fn half_a_byte_a_strange_letter_and_too_much_are_refused() {
        for wrong in ["f", "0g", "0x", " 0", "é"] {
            let refused = Err(RepresentationError::Malformed.into());
            assert_eq!(decode_hex(wrong, HexCase::Any, 9), refused, "{wrong}");
        }
        assert_eq!(
            decode_hex("0000", HexCase::Any, 1),
            Err(ValidationError::OutOfRange.into())
        );
    }
}
