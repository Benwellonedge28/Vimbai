//! Content that fails its digest. It is reported by segment and chunk and set aside; it is never repaired by guessing,
//! and the rest of the container is not reported as recovered because of it.

use crate::container::chunking::chunk::Chunk;

pub fn damaged(chunks: &[Chunk], recorded: &[String]) -> Vec<(String, u32)> {
    chunks
        .iter()
        .zip(recorded)
        .filter(|(chunk, digest)| !chunk.intact() || &chunk.sha256 != *digest)
        .map(|(chunk, _)| (chunk.segment.clone(), chunk.index))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::chunking::sequence::cut;

    #[test]
    fn a_damaged_chunk_is_named() {
        let mut chunks = cut("ledger", b"abcdef", 2).unwrap();
        let recorded: Vec<String> = chunks.iter().map(|chunk| chunk.sha256.clone()).collect();
        chunks[1].bytes = b"xx".to_vec();
        assert_eq!(damaged(&chunks, &recorded), [("ledger".to_string(), 1)]);
    }
}
