//! The container is intact when every byte before its trailer hashes to the digest in the trailer.

use crate::errors::BookError;

/// The length of the trailer: a hex SHA-256.
pub const TRAILER: usize = 64;

pub fn trailer_for(body: &[u8]) -> Vec<u8> {
    vimbai_common::hash::sha256_hex(body).into_bytes()
}

/// Split a container into its body and check the trailer.
pub fn check(container: &[u8]) -> Result<&[u8], BookError> {
    let split = container.len().checked_sub(TRAILER).ok_or_else(|| {
        BookError::IncompleteEvidence("The container is too short to hold its digest.".into())
    })?;
    let (body, trailer) = container.split_at(split);
    if trailer_for(body) == trailer {
        Ok(body)
    } else {
        Err(BookError::Conflict(
            "The container does not match its own digest.".into(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_truncated_or_altered_container_is_caught() {
        let mut whole = b"body".to_vec();
        whole.extend(trailer_for(b"body"));
        assert_eq!(check(&whole).unwrap(), b"body");
        whole[0] = b'B';
        assert!(check(&whole).is_err());
        assert!(check(b"short").is_err());
    }
}
