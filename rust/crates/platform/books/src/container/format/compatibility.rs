//! Whether this engine can read a container: its magic, then its version, then its required features, in that order,
//! with the first failure named.

use std::collections::BTreeSet;

use super::{features, identifier, version::Version};
use crate::errors::BookError;

pub fn readable(head: &[u8], required: &BTreeSet<String>) -> Result<Version, BookError> {
    if !identifier::recognised(head) {
        return Err(BookError::InvalidDescriptor(
            "This is not a Book container.".into(),
        ));
    }
    let bytes: [u8; 4] = head
        .get(6..10)
        .and_then(|slice| slice.try_into().ok())
        .ok_or_else(|| {
            BookError::InvalidDescriptor("The container ends inside its header.".into())
        })?;
    let version = Version::from_bytes(bytes);
    version.readable()?;
    features::check(required)?;
    Ok(version)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_failure_is_named() {
        assert!(readable(b"PK", &BTreeSet::new())
            .unwrap_err()
            .message()
            .contains("not a Book container"));
        assert!(readable(b"VBOOK\0\x02\x00\x00\x00", &BTreeSet::new()).is_err());
        assert_eq!(
            readable(b"VBOOK\0\x01\x00\x03\x00", &BTreeSet::new()).unwrap(),
            Version { major: 1, minor: 3 }
        );
    }
}
