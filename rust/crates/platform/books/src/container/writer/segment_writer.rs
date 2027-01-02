//! Writing one segment's chunks, and recording which source records it covers and that each chunk was written.

use crate::container::chunking::sequence;
use crate::container::segments::descriptor::SegmentDescriptor;
use crate::errors::BookError;

/// What was written for a segment: its chunk bytes in order and the count written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written {
    pub segment: String,
    pub chunks_written: usize,
    /// The first and last source sequence this segment covers, when it holds ordered records.
    pub covers: Option<(i64, i64)>,
}

pub fn write(
    descriptor: &SegmentDescriptor,
    bytes: &[u8],
    size: usize,
    covers: Option<(i64, i64)>,
    out: &mut Vec<u8>,
) -> Result<Written, BookError> {
    let chunks = sequence::cut(&descriptor.id, bytes, size)?;
    if chunks
        .iter()
        .map(|chunk| &chunk.sha256)
        .ne(descriptor.chunks.iter())
    {
        return Err(BookError::Conflict(format!(
            "{} changed after it was described.",
            descriptor.id
        )));
    }
    for chunk in &chunks {
        out.extend_from_slice(&chunk.bytes);
    }
    Ok(Written {
        segment: descriptor.id.clone(),
        chunks_written: chunks.len(),
        covers,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::segments::descriptor::Kind;

    #[test]
    fn a_segment_changed_after_description_is_not_written() {
        let descriptor = SegmentDescriptor::describe("s", Kind::Binary, "c", b"abcdef", 4).unwrap();
        let mut out = Vec::new();
        assert_eq!(
            write(&descriptor, b"abcdef", 4, None, &mut out)
                .unwrap()
                .chunks_written,
            2
        );
        assert_eq!(out, b"abcdef");
        assert!(write(&descriptor, b"abcdeX", 4, None, &mut Vec::new()).is_err());
    }
}
