//! Extracting segments from an opened container, each checked chunk by chunk and as a whole against the manifest.

use std::collections::BTreeMap;

use super::opening::Opened;
use crate::container::chunking::chunk::Chunk;
use crate::container::chunking::{sequence, validation as chunk_validation};
use crate::container::segments::validation;
use crate::errors::BookError;

pub fn extract(opened: &Opened<'_>) -> Result<BTreeMap<String, Vec<u8>>, BookError> {
    let mut at = 0;
    let mut segments = BTreeMap::new();
    for descriptor in &opened.manifest.segments {
        let mut chunks = Vec::with_capacity(descriptor.chunk_lengths.len());
        for (index, length) in descriptor.chunk_lengths.iter().enumerate() {
            let bytes = opened.body.get(at..at + length).ok_or_else(|| {
                BookError::IncompleteEvidence(format!("{} is cut short.", descriptor.id))
            })?;
            let index = u32::try_from(index)
                .map_err(|_| BookError::BudgetExceeded("Too many chunks.".into()))?;
            chunks.push(Chunk::new(&descriptor.id, index, bytes.to_vec()));
            at += length;
        }
        chunk_validation::against(&chunks, &descriptor.chunks)?;
        let bytes = sequence::join(&chunks)?;
        validation::check(descriptor, &bytes)?;
        segments.insert(descriptor.id.clone(), bytes);
    }
    if at != opened.body.len() {
        return Err(BookError::Conflict(
            "The container holds bytes its manifest does not name.".into(),
        ));
    }
    Ok(segments)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::reader::opening::open;
    use crate::container::writer::creation::sample_container;

    #[test]
    fn extracted_segments_match_what_was_written() {
        let (_, bytes) = sample_container();
        let segments = extract(&open(&bytes).unwrap()).unwrap();
        assert_eq!(segments["ledger.records"], b"{\"id\":\"e1\"}\n");
    }
}
