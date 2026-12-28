//! Reading a key that has to be spelled one way.

use super::validate_key;
use crate::errors::RepresentationError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spelling {
    /// Any key, kept letter for letter.
    AsWritten,
    /// Lower-case hexadecimal in five parts, as `0f8fad5b-d9cb-469f-a165-70867728950e`.
    Uuid,
    /// The same, but capitals are accepted and made lower case. For keys written by older systems.
    UuidAnyCase,
}

/// Reading a key does not mean that anything has it.
pub fn read_key(text: &str, spelling: Spelling) -> Result<String, RepresentationError> {
    if spelling == Spelling::AsWritten {
        validate_key(text)?;
        return Ok(text.to_string());
    }
    let shaped = text.len() == 36
        && text.bytes().enumerate().all(|(at, byte)| match at {
            8 | 13 | 18 | 23 => byte == b'-',
            _ => byte.is_ascii_hexdigit(),
        });
    if !shaped {
        return Err(RepresentationError::Malformed);
    }
    let lower = text.to_ascii_lowercase();
    if spelling == Spelling::Uuid && lower != text {
        return Err(RepresentationError::NonCanonical);
    }
    Ok(lower)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capitals_are_accepted_only_where_older_keys_are_expected() {
        let lower = "0f8fad5b-d9cb-469f-a165-70867728950e";
        let upper = lower.to_uppercase();
        assert_eq!(read_key(lower, Spelling::Uuid), Ok(lower.into()));
        assert_eq!(
            read_key(&upper, Spelling::Uuid),
            Err(RepresentationError::NonCanonical)
        );
        assert_eq!(read_key(&upper, Spelling::UuidAnyCase), Ok(lower.into()));
        assert_eq!(read_key(&upper, Spelling::AsWritten), Ok(upper));
    }

    #[test]
    fn a_misshapen_key_is_refused_not_repaired() {
        for wrong in [
            "",
            "0f8fad5bd9cb469fa16570867728950e",
            "{0f8fad5b-d9cb-469f-a165-70867728950e}",
            "0f8fad5b-d9cb-469f-a165-70867728950g",
            "0f8fad5b-d9cb-469f-a165-7086772895é",
        ] {
            assert_eq!(
                read_key(wrong, Spelling::UuidAnyCase),
                Err(RepresentationError::Malformed),
                "{wrong}"
            );
        }
    }
}
