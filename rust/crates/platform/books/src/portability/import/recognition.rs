//! Recognising what was handed in: not a Book container at all, a container of an edition this version cannot read, or
//! one it can. Neither of the first two is an empty import.

use crate::container::compatibility::version_detection;
use crate::container::format::version::READABLE_MAJORS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recognised {
    UnknownFormat,
    UnsupportedEdition,
    Readable,
}

pub fn recognise(head: &[u8]) -> Recognised {
    match version_detection::detect(head) {
        None => Recognised::UnknownFormat,
        Some(version) if READABLE_MAJORS.contains(&version.major) => Recognised::Readable,
        Some(_) => Recognised::UnsupportedEdition,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_and_unsupported_are_told_apart() {
        assert_eq!(recognise(b"PK"), Recognised::UnknownFormat);
        assert_eq!(
            recognise(b"VBOOK\0\x05\x00\x00\x00"),
            Recognised::UnsupportedEdition
        );
        assert_eq!(recognise(b"VBOOK\0\x01\x00\x00\x00"), Recognised::Readable);
    }
}
