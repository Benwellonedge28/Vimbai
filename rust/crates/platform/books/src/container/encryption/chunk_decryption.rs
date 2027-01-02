//! Opening a segment's chunks. Each chunk's outcome is reported; one chunk the provider would not open means the
//! segment cannot be recovered, and nothing of it is released as if it were whole.

use super::authenticated_data;
use super::context::Context;
use super::provider::ChunkProtector;
use crate::contracts::Outcome;
use crate::errors::BookError;

pub fn open(
    protector: &dyn ChunkProtector,
    context: &Context,
    segment: &str,
    sealed: &[Vec<u8>],
) -> Result<Vec<u8>, BookError> {
    let mut out = Vec::new();
    for (index, chunk) in sealed.iter().enumerate() {
        let number = u32::try_from(index)
            .map_err(|_| BookError::BudgetExceeded("Too many chunks.".into()))?;
        match protector.open(
            &authenticated_data::for_chunk(context, segment, number),
            chunk,
        ) {
            Outcome::Qualified(bytes) => out.extend(bytes),
            Outcome::Unavailable(why) => return Err(BookError::CapabilityUnavailable(why)),
            Outcome::Unqualified(why) | Outcome::Unresolved(why) => {
                return Err(BookError::IncompleteEvidence(format!(
                    "Chunk {index} of {segment} could not be opened: {why}"
                )))
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::chunking::sequence::cut;
    use crate::container::encryption::chunk_encryption::seal;
    use crate::container::encryption::provider::Fake;

    #[test]
    fn one_unopened_chunk_recovers_nothing() {
        let context = Context::new("p", 1, 1).unwrap();
        let sealed: Vec<Vec<u8>> = seal(&Fake, &context, &cut("ledger", b"abcdefgh", 3).unwrap())
            .chunks
            .into_iter()
            .flatten()
            .collect();
        assert_eq!(
            open(&Fake, &context, "ledger", &sealed).unwrap(),
            b"abcdefgh"
        );
        let mut swapped = sealed.clone();
        swapped.swap(0, 1);
        assert!(open(&Fake, &context, "ledger", &swapped).is_err());
        assert!(open(&Fake, &Context::new("p", 2, 1).unwrap(), "ledger", &sealed).is_err());
    }
}
