//! Admitting text from outside.

use crate::errors::{CommonError, RepresentationError, ValidationError};

/// What the caller accepts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextRule {
    /// In bytes, which is what storage counts. A letter outside English takes two to four.
    pub longest: usize,
    pub blank_allowed: bool,
    /// Line breaks and tabs. Every other control character is always refused.
    pub lines_allowed: bool,
}

/// The text exactly as it was given, or an error. It is never trimmed, shortened or respelled, and the error does not repeat it.
pub fn admit_text<'a>(bytes: &'a [u8], rule: &TextRule) -> Result<&'a str, CommonError> {
    // the length comes first, so that a huge input is refused before it is read
    if bytes.len() > rule.longest {
        return Err(ValidationError::OutOfRange.into());
    }
    let text = std::str::from_utf8(bytes).map_err(|_| RepresentationError::UnsupportedEncoding)?;
    let allowed =
        |c: char| !c.is_control() || (rule.lines_allowed && matches!(c, '\n' | '\r' | '\t'));
    if !text.chars().all(allowed) {
        return Err(RepresentationError::Malformed.into());
    }
    if text.trim().is_empty() && !rule.blank_allowed {
        return Err(ValidationError::Missing.into());
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINE: TextRule = TextRule {
        longest: 8,
        blank_allowed: false,
        lines_allowed: false,
    };

    #[test]
    fn text_is_kept_as_it_is_or_refused() {
        assert_eq!(admit_text(" Café ".as_bytes(), &LINE), Ok(" Café "));
        assert_eq!(
            admit_text("123456789".as_bytes(), &LINE),
            Err(ValidationError::OutOfRange.into())
        );
        assert_eq!(
            admit_text(b"\xff", &LINE),
            Err(RepresentationError::UnsupportedEncoding.into())
        );
        assert_eq!(
            admit_text(b"  ", &LINE),
            Err(ValidationError::Missing.into())
        );
    }

    #[test]
    fn line_breaks_need_permission_and_other_control_characters_never_get_it() {
        let lines = TextRule {
            lines_allowed: true,
            ..LINE
        };
        assert!(admit_text(b"a\nb", &LINE).is_err());
        assert_eq!(admit_text(b"a\nb", &lines), Ok("a\nb"));
        assert!(admit_text(b"a\0b", &lines).is_err());
    }
}
