//! A document in a snapshot. Without its bytes the historical view of it is not verified, whatever the record says.

use super::integrity::intact;
use super::Document;

pub fn verified_view(document: &Document, bytes: Option<&[u8]>) -> bool {
    bytes.is_some_and(|bytes| intact(document, bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::document_component::receipt;

    #[test]
    fn missing_bytes_block_a_verified_view() {
        let document = receipt(b"%PDF");
        assert!(!verified_view(&document, None));
        assert!(verified_view(&document, Some(b"%PDF")));
    }
}
