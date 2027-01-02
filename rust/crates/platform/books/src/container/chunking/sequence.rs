//! Cutting a segment into its chunks, in order, and joining them back.

use super::boundaries;
use super::chunk::Chunk;
use crate::errors::BookError;

pub fn cut(segment: &str, bytes: &[u8], size: usize) -> Result<Vec<Chunk>, BookError> {
    boundaries::ranges(bytes.len(), size)?
        .into_iter()
        .enumerate()
        .map(|(index, (start, end))| {
            let index = u32::try_from(index)
                .map_err(|_| BookError::BudgetExceeded("A segment has too many chunks.".into()))?;
            Ok(Chunk::new(segment, index, bytes[start..end].to_vec()))
        })
        .collect()
}

/// Join a segment's chunks. They must be numbered 0, 1, 2 with none missing or repeated, and each intact.
pub fn join(chunks: &[Chunk]) -> Result<Vec<u8>, BookError> {
    let mut out = Vec::new();
    for (expected, chunk) in chunks.iter().enumerate() {
        if usize::try_from(chunk.index).ok() != Some(expected) {
            return Err(BookError::InvalidDescriptor(format!(
                "Chunk {expected} of {} is missing or out of order.",
                chunk.segment
            )));
        }
        if !chunk.intact() {
            return Err(BookError::Conflict(format!(
                "Chunk {expected} of {} does not match its digest.",
                chunk.segment
            )));
        }
        out.extend_from_slice(&chunk.bytes);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cut_and_join_round_trip_and_a_gap_is_caught() {
        let bytes: Vec<u8> = (0..=255u8).cycle().take(1000).collect();
        let chunks = cut("ledger", &bytes, 300).unwrap();
        assert_eq!(chunks.len(), 4);
        assert_eq!(join(&chunks).unwrap(), bytes);
        let gap = [chunks[0].clone(), chunks[2].clone()];
        assert!(join(&gap).is_err());
    }
}
