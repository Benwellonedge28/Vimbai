//! How a Book container is recognised: its first six bytes, and the id a container takes from its own manifest.

/// The bytes every Book container starts with.
pub const MAGIC: &[u8; 6] = b"VBOOK\0";

/// Whether `bytes` start like a Book container. This only recognises the file; it proves nothing about its content.
pub fn recognised(bytes: &[u8]) -> bool {
    bytes.starts_with(MAGIC)
}

/// A container's id: the digest of its manifest bytes, so the same content has the same id wherever it is.
pub fn container_id(manifest_bytes: &[u8]) -> String {
    format!(
        "vbook-{}",
        &vimbai_common::hash::sha256_hex(manifest_bytes)[..32]
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognition_is_by_magic_and_ids_by_manifest() {
        assert!(recognised(b"VBOOK\0\x01\x00"));
        assert!(!recognised(b"PK\x03\x04"));
        assert_eq!(container_id(b"{}"), container_id(b"{}"));
        assert_ne!(container_id(b"{}"), container_id(b"{ }"));
    }
}
