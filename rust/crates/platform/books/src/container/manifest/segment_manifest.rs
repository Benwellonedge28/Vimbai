//! The segments a container carries, in the order their chunks are written.

use std::collections::BTreeSet;

use crate::container::segments::descriptor::SegmentDescriptor;
use crate::errors::BookError;

/// Check that no two segments share an id.
pub fn distinct(segments: &[SegmentDescriptor]) -> Result<(), BookError> {
    let mut seen = BTreeSet::new();
    match segments
        .iter()
        .find(|segment| !seen.insert(segment.id.as_str()))
    {
        Some(repeat) => Err(BookError::InvalidDescriptor(format!(
            "Segment {} appears twice.",
            repeat.id
        ))),
        None => Ok(()),
    }
}

/// Total bytes of all segments, as the manifest says.
pub fn total_length(segments: &[SegmentDescriptor]) -> usize {
    segments.iter().map(|segment| segment.length).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::segments::descriptor::Kind;

    #[test]
    fn a_repeated_segment_is_refused() {
        let one = SegmentDescriptor::describe("s", Kind::Binary, "c", b"ab", 8).unwrap();
        assert!(distinct(std::slice::from_ref(&one)).is_ok());
        assert!(distinct(&[one.clone(), one.clone()]).is_err());
        assert_eq!(total_length(&[one]), 2);
    }
}
