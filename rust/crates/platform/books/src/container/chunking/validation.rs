//! Checking a segment's chunks against what its manifest says: the count and each digest.

use super::chunk::Chunk;
use crate::errors::BookError;

pub fn against(chunks: &[Chunk], digests: &[String]) -> Result<(), BookError> {
    if chunks.len() != digests.len() {
        return Err(BookError::IncompleteEvidence(format!(
            "Expected {} chunks, found {}.",
            digests.len(),
            chunks.len()
        )));
    }
    match chunks
        .iter()
        .zip(digests)
        .position(|(chunk, digest)| !chunk.intact() || &chunk.sha256 != digest)
    {
        Some(index) => Err(BookError::Conflict(format!(
            "Chunk {index} does not match the manifest."
        ))),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_and_digests_both_matter() {
        let chunks = [Chunk::new("s", 0, b"x".to_vec())];
        let digests = vec![chunks[0].sha256.clone()];
        assert!(against(&chunks, &digests).is_ok());
        assert!(against(&chunks, &[]).is_err());
        assert!(against(&chunks, &["0".repeat(64)]).is_err());
    }
}
