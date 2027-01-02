//! Importing a document from a package: its bytes must match the digest it was exported with.

use super::Document;
use crate::errors::BookError;

pub fn import(expected: &Document, bytes: &[u8]) -> Result<Document, BookError> {
    if vimbai_common::hash::sha256_hex(bytes) != expected.sha256 {
        return Err(BookError::Conflict(format!(
            "Document {} arrived changed.",
            expected.id
        )));
    }
    Ok(expected.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::document_component::receipt;

    #[test]
    fn a_changed_document_is_refused() {
        assert!(import(&receipt(b"a"), b"a").is_ok());
        assert!(import(&receipt(b"a"), b"b").is_err());
    }
}
