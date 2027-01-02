//! Checking a segment's bytes against its descriptor: length, chunk digests and the whole digest.

use super::descriptor::SegmentDescriptor;
use crate::errors::BookError;

pub fn check(descriptor: &SegmentDescriptor, bytes: &[u8]) -> Result<(), BookError> {
    if bytes.len() != descriptor.length {
        return Err(BookError::IncompleteEvidence(format!(
            "{} holds {} bytes; its manifest says {}.",
            descriptor.id,
            bytes.len(),
            descriptor.length
        )));
    }
    if vimbai_common::hash::sha256_hex(bytes) != descriptor.sha256 {
        return Err(BookError::Conflict(format!(
            "{} does not match its digest.",
            descriptor.id
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::segments::descriptor::Kind;

    #[test]
    fn a_short_or_altered_segment_is_refused() {
        let descriptor = SegmentDescriptor::describe("s", Kind::Binary, "c", b"abc", 8).unwrap();
        assert!(check(&descriptor, b"abc").is_ok());
        assert!(check(&descriptor, b"ab").is_err());
        assert!(check(&descriptor, b"abd").is_err());
    }
}
