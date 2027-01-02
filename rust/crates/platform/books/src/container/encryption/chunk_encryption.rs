//! Sealing a segment's chunks. The writer tracks which chunks the provider sealed against how many there are, so a
//! partly sealed segment is never taken for a sealed one.

use super::authenticated_data;
use super::context::Context;
use super::provider::ChunkProtector;
use crate::container::chunking::chunk::Chunk;
use crate::contracts::Outcome;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sealed {
    pub chunks: Vec<Option<Vec<u8>>>,
}

impl Sealed {
    pub fn covered(&self) -> usize {
        self.chunks.iter().filter(|chunk| chunk.is_some()).count()
    }

    pub fn complete(&self) -> bool {
        !self.chunks.is_empty() && self.covered() == self.chunks.len()
    }
}

pub fn seal(protector: &dyn ChunkProtector, context: &Context, chunks: &[Chunk]) -> Sealed {
    Sealed {
        chunks: chunks
            .iter()
            .map(|chunk| {
                match protector.seal(
                    &authenticated_data::for_chunk(context, &chunk.segment, chunk.index),
                    &chunk.bytes,
                ) {
                    Outcome::Qualified(sealed) => Some(sealed),
                    _ => None,
                }
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::chunking::sequence::cut;
    use crate::container::encryption::provider::Fake;

    #[test]
    fn every_chunk_is_sealed_and_counted() {
        let context = Context::new("p", 1, 1).unwrap();
        let sealed = seal(&Fake, &context, &cut("ledger", b"abcdefgh", 3).unwrap());
        assert_eq!(sealed.covered(), 3);
        assert!(sealed.complete());
    }
}
