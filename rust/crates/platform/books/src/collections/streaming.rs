//! Streaming a collection's package chunk by chunk. If the last chunk never arrives it stays incomplete, however right
//! its metadata looks.

use crate::container::chunking::chunk::Chunk;
use crate::container::chunking::validation;

pub fn complete(received: &[Chunk], expected: &[String]) -> bool {
    validation::against(received, expected).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::chunking::sequence::cut;

    #[test]
    fn a_missing_last_chunk_is_incomplete() {
        let chunks = cut("receipts", b"abcdef", 2).unwrap();
        let expected: Vec<String> = chunks.iter().map(|chunk| chunk.sha256.clone()).collect();
        assert!(complete(&chunks, &expected));
        assert!(!complete(&chunks[..2], &expected));
    }
}
