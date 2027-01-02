//! Where chunks start and end in a segment: every chunk is full except the last. An empty segment has one empty chunk,
//! so empty and missing stay different.

use crate::errors::BookError;

/// The (start, end) byte range of each chunk of a segment `length` bytes long.
pub fn ranges(length: usize, size: usize) -> Result<Vec<(usize, usize)>, BookError> {
    if size == 0 {
        return Err(BookError::InvalidDescriptor(
            "A chunk has a size above zero.".into(),
        ));
    }
    if length == 0 {
        return Ok(vec![(0, 0)]);
    }
    Ok((0..length)
        .step_by(size)
        .map(|start| (start, (start + size).min(length)))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_chunk_is_the_short_one() {
        assert_eq!(ranges(10, 4).unwrap(), [(0, 4), (4, 8), (8, 10)]);
        assert_eq!(ranges(0, 4).unwrap(), [(0, 0)]);
        assert!(ranges(1, 0).is_err());
    }
}
