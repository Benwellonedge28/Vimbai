//! The container format's version. A reader takes any minor version of a major it knows; a newer major is refused by
//! name, never read as if it were older.

use crate::errors::BookError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub major: u16,
    pub minor: u16,
}

/// The version this engine writes.
pub const CURRENT: Version = Version { major: 1, minor: 0 };

/// The majors this engine reads.
pub const READABLE_MAJORS: [u16; 1] = [1];

impl Version {
    pub fn to_bytes(self) -> [u8; 4] {
        let [a, b] = self.major.to_le_bytes();
        let [c, d] = self.minor.to_le_bytes();
        [a, b, c, d]
    }

    pub fn from_bytes(bytes: [u8; 4]) -> Self {
        Version {
            major: u16::from_le_bytes([bytes[0], bytes[1]]),
            minor: u16::from_le_bytes([bytes[2], bytes[3]]),
        }
    }

    pub fn readable(self) -> Result<(), BookError> {
        if READABLE_MAJORS.contains(&self.major) {
            Ok(())
        } else {
            Err(BookError::UnsupportedEdition(format!(
                "This container was written in format {}.{}, which this version cannot read.",
                self.major, self.minor
            )))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_newer_major_is_refused_and_minors_are_read() {
        assert_eq!(Version::from_bytes(CURRENT.to_bytes()), CURRENT);
        assert!(Version { major: 1, minor: 7 }.readable().is_ok());
        assert!(Version { major: 2, minor: 0 }.readable().is_err());
    }
}
