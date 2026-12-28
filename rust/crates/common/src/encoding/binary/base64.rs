//! Four characters for every three bytes, as RFC 4648 has it.

use crate::errors::{CommonError, RepresentationError, ValidationError};

/// The two alphabets differ in their last two characters. The caller says which is meant, and the other is not tried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Base64 {
    /// `+` and `/`, filled up with `=`.
    Standard,
    /// `-` and `_`, never filled up. As in web addresses and tokens.
    Url,
}

impl Base64 {
    fn alphabet(self) -> &'static [u8; 64] {
        match self {
            Base64::Standard => b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/",
            Base64::Url => b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_",
        }
    }

    fn value(self, character: u8) -> Result<u32, RepresentationError> {
        let place = match character {
            b'A'..=b'Z' => character - b'A',
            b'a'..=b'z' => character - b'a' + 26,
            b'0'..=b'9' => character - b'0' + 52,
            _ if character == self.alphabet()[62] => 62,
            _ if character == self.alphabet()[63] => 63,
            _ => return Err(RepresentationError::Malformed),
        };
        Ok(place.into())
    }
}

pub fn encode_base64(bytes: &[u8], variant: Base64) -> String {
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for group in bytes.chunks(3) {
        let bits = (0..3).fold(0, |bits, at| {
            bits << 8 | u32::from(group.get(at).copied().unwrap_or(0))
        });
        for at in 0..4 {
            if at <= group.len() {
                let place = bits >> (18 - 6 * at) & 0x3f;
                text.push(char::from(variant.alphabet()[place as usize]));
            } else if variant == Base64::Standard {
                text.push('=');
            }
        }
    }
    text
}

/// At most `longest` bytes, checked before anything is read.
///
/// Every value can be written in one way only. Leftover bits that are not zero, missing or needless `=` and line breaks are refused.
pub fn decode_base64(text: &str, variant: Base64, longest: usize) -> Result<Vec<u8>, CommonError> {
    if text.len() / 4 * 3 > longest.saturating_add(2) {
        return Err(ValidationError::OutOfRange.into());
    }
    let text = match variant {
        Base64::Url => text,
        Base64::Standard if !text.len().is_multiple_of(4) => {
            return Err(RepresentationError::Malformed.into());
        }
        Base64::Standard => match text.strip_suffix("==") {
            Some(text) if text.len() % 4 == 2 => text,
            _ => text.strip_suffix('=').unwrap_or(text),
        },
    };
    let mut bytes = Vec::with_capacity(text.len() / 4 * 3 + 2);
    for group in text.as_bytes().chunks(4) {
        // one character holds six bits, which is not a byte yet
        if group.len() == 1 {
            return Err(RepresentationError::Malformed.into());
        }
        let mut bits = 0;
        for &character in group {
            bits = bits << 6 | variant.value(character)?;
        }
        let spare = group.len() * 6 % 8;
        if bits & ((1 << spare) - 1) != 0 {
            return Err(RepresentationError::NonCanonical.into());
        }
        let bits = (bits >> spare).to_be_bytes();
        bytes.extend_from_slice(&bits[5 - group.len()..]);
    }
    if bytes.len() > longest {
        return Err(ValidationError::OutOfRange.into());
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_published_examples_hold() {
        for (plain, text) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            let bytes = plain.as_bytes();
            assert_eq!(encode_base64(bytes, Base64::Standard), text);
            assert_eq!(
                decode_base64(text, Base64::Standard, bytes.len()),
                Ok(bytes.to_vec())
            );
            let bare = text.trim_end_matches('=');
            assert_eq!(encode_base64(bytes, Base64::Url), bare);
            assert_eq!(
                decode_base64(bare, Base64::Url, bytes.len()),
                Ok(bytes.to_vec())
            );
        }
    }

    #[test]
    fn every_byte_comes_back_at_every_length() {
        let bytes: Vec<u8> = (0..=255).rev().collect();
        for length in 0..=bytes.len() {
            let part = &bytes[..length];
            for variant in [Base64::Standard, Base64::Url] {
                let text = encode_base64(part, variant);
                assert_eq!(decode_base64(&text, variant, length), Ok(part.to_vec()));
                if length > 0 {
                    assert_eq!(
                        decode_base64(&text, variant, length - 1),
                        Err(ValidationError::OutOfRange.into())
                    );
                }
            }
        }
    }

    #[test]
    fn a_second_way_of_writing_the_same_bytes_is_refused() {
        for (wrong, variant) in [
            ("Zh==", Base64::Standard),
            ("Zh", Base64::Url),
            ("Zg", Base64::Standard),
            ("Zg==", Base64::Url),
            ("Zm9v====", Base64::Standard),
            ("Z===", Base64::Standard),
            ("Zm9vY", Base64::Url),
            ("Zm9v\n", Base64::Url),
            ("-_-_", Base64::Standard),
            ("+/+/", Base64::Url),
            ("=", Base64::Url),
            ("Zg==Zg==", Base64::Standard),
        ] {
            assert!(decode_base64(wrong, variant, 99).is_err(), "{wrong}");
        }
    }
}
