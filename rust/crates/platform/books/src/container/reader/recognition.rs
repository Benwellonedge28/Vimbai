//! Recognising a container from its first bytes, before anything else is read.

use crate::container::format::identifier;

pub fn is_container(head: &[u8]) -> bool {
    identifier::recognised(head)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_zip_is_not_a_container() {
        assert!(!is_container(b"PK\x03\x04"));
        assert!(is_container(b"VBOOK\0"));
    }
}
