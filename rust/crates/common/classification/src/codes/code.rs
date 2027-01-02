//! A code, exactly as written.

use std::fmt;

use crate::ClassificationError;

/// `0010`, `A.01`, `ORG:AGRICULTURE:001`. A code is text: it is never read as a number, its zeros and separators are kept, and
/// letters are compared as written.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClassificationCode(String);

impl ClassificationCode {
    pub fn new(text: &str) -> Result<Self, ClassificationError> {
        let fits = !text.is_empty()
            && text.len() <= 128
            && text == text.trim()
            && !text.chars().any(char::is_control);
        if fits {
            Ok(Self(text.to_owned()))
        } else {
            Err(ClassificationError::unreadable("a code", text))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The parts between a scheme's separators: `01.11` with `.` gives `01` and `11`.
    pub fn segments(&self, separator: char) -> impl Iterator<Item = &str> {
        self.0.split(separator)
    }
}

impl fmt::Display for ClassificationCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_keeps_its_zeros_and_its_separators() {
        let code = ClassificationCode::new("0101.21").expect("a code");
        assert_eq!(code.segments('.').collect::<Vec<_>>(), ["0101", "21"]);
        assert_ne!(code, ClassificationCode::new("101.21").expect("a code"));
        for wrong in ["", " 01", "01 ", "0\n1"] {
            assert!(ClassificationCode::new(wrong).is_err(), "{wrong:?}");
        }
    }
}
