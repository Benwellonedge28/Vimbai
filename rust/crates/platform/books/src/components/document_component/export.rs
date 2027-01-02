//! Exporting documents: each as a binary segment at its exact edition, checked against its own digest before it goes.

use super::integrity::intact;
use super::Document;
use crate::container::segments::binary_content;
use crate::container::segments::descriptor::SegmentDescriptor;
use crate::errors::BookError;

pub fn export(document: &Document, bytes: &[u8]) -> Result<SegmentDescriptor, BookError> {
    if !intact(document, bytes) {
        return Err(BookError::Conflict(format!(
            "Document {} does not match its recorded edition.",
            document.id
        )));
    }
    binary_content::build(
        "documents",
        &format!("{}.e{}", document.id, document.edition),
        bytes,
        crate::container::chunking::CHUNK_SIZE,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::document_component::receipt;

    #[test]
    fn a_document_goes_out_at_its_edition() {
        let segment = export(&receipt(b"%PDF"), b"%PDF").unwrap();
        assert_eq!(segment.id, "documents.binary.doc-1.e1");
        assert!(export(&receipt(b"%PDF"), b"%PDX").is_err());
    }
}
