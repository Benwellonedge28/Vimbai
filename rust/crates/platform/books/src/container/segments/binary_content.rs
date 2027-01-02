//! A binary segment: an attachment's bytes as they are, under the id of the document it belongs to.

use super::descriptor::{Kind, SegmentDescriptor};
use crate::errors::BookError;

pub fn build(
    component: &str,
    document: &str,
    bytes: &[u8],
    chunk_size: usize,
) -> Result<SegmentDescriptor, BookError> {
    SegmentDescriptor::describe(
        &format!("{component}.binary.{document}"),
        Kind::Binary,
        component,
        bytes,
        chunk_size,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_attachment_keeps_its_own_digest() {
        let descriptor = build("documents", "receipt-1", b"%PDF", 1024).unwrap();
        assert_eq!(descriptor.sha256, vimbai_common::hash::sha256_hex(b"%PDF"));
    }
}
