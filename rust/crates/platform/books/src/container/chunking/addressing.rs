//! Finding a chunk by its segment and number, and the byte range a reader needs for a given offset.

use super::chunk::Chunk;

pub fn find<'a>(chunks: &'a [Chunk], segment: &str, index: u32) -> Option<&'a Chunk> {
    chunks
        .iter()
        .find(|chunk| chunk.segment == segment && chunk.index == index)
}

/// The chunk number holding byte `offset` of a segment, and the position inside it.
pub fn locate(offset: usize, size: usize) -> (usize, usize) {
    if size == 0 {
        return (0, 0);
    }
    (offset / size, offset % size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_offset_maps_to_its_chunk() {
        assert_eq!(locate(700, 300), (2, 100));
        let chunks = [Chunk::new("a", 0, vec![1]), Chunk::new("b", 0, vec![2])];
        assert_eq!(find(&chunks, "b", 0).unwrap().bytes, [2]);
        assert!(find(&chunks, "b", 1).is_none());
    }
}
