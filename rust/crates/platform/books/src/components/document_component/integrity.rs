//! A document is intact when its bytes hash to the digest recorded for its edition.

use super::Document;

pub fn intact(document: &Document, bytes: &[u8]) -> bool {
    vimbai_common::hash::sha256_hex(bytes) == document.sha256
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::document_component::receipt;

    #[test]
    fn changed_bytes_are_caught() {
        assert!(intact(&receipt(b"%PDF-1"), b"%PDF-1"));
        assert!(!intact(&receipt(b"%PDF-1"), b"%PDF-2"));
    }
}
