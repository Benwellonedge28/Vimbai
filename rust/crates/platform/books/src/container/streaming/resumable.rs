//! Resuming a transfer after it stopped: from the first chunk not yet checked, never from a guess. Chunks already
//! checked are kept; nothing before them is sent again.

use crate::container::chunking::chunk::Chunk;

/// The first chunk number still needed, given the chunks received so far and the digests expected.
pub fn resume_from(received: &[Chunk], expected: &[String]) -> usize {
    received
        .iter()
        .zip(expected)
        .take_while(|(chunk, digest)| chunk.intact() && &chunk.sha256 == *digest)
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::chunking::sequence::cut;

    #[test]
    fn a_transfer_resumes_at_the_first_bad_chunk() {
        let chunks = cut("s", b"abcdefgh", 2).unwrap();
        let expected: Vec<String> = chunks.iter().map(|chunk| chunk.sha256.clone()).collect();
        let mut received = chunks[..3].to_vec();
        assert_eq!(resume_from(&received, &expected), 3);
        received[1].bytes = b"xx".to_vec();
        assert_eq!(resume_from(&received, &expected), 1);
    }
}
