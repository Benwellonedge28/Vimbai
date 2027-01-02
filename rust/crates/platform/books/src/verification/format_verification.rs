//! Checking the container's format: recognised and at a version this engine reads.

use super::Check;
use crate::container::format::compatibility;

pub fn check(container: &[u8]) -> Check {
    Check::from(
        "format",
        compatibility::readable(container, &Default::default())
            .map(|_| ())
            .map_err(|error| error.message().to_owned()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_format_fails() {
        assert!(check(b"VBOOK\0\x01\x00\x00\x00").passed);
        assert!(!check(b"PK").passed);
    }
}
