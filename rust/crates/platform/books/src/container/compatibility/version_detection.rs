//! Which version wrote a container, read from its header alone.

use crate::container::format::identifier;
use crate::container::format::version::Version;

pub fn detect(head: &[u8]) -> Option<Version> {
    if !identifier::recognised(head) {
        return None;
    }
    head.get(6..10)
        .and_then(|slice| slice.try_into().ok())
        .map(Version::from_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_version_is_read_from_the_header() {
        assert_eq!(
            detect(b"VBOOK\0\x01\x00\x02\x00"),
            Some(Version { major: 1, minor: 2 })
        );
        assert_eq!(detect(b"nope"), None);
    }
}
