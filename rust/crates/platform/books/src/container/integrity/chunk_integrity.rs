//! A chunk is intact when its bytes hash to the digest recorded for it.

use crate::container::chunking::chunk::Chunk;

pub fn intact(chunk: &Chunk, recorded: &str) -> bool {
    chunk.intact() && chunk.sha256 == recorded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chunk_is_checked_against_the_record() {
        let chunk = Chunk::new("s", 0, b"x".to_vec());
        assert!(intact(&chunk, &chunk.sha256.clone()));
        assert!(!intact(&chunk, "other"));
    }
}
