//! Reading a container from any `Read` in pieces, into a bounded buffer, checking for cancellation as it goes.

use std::io::Read;

use super::buffering::Buffer;
use super::cancellation::Cancel;
use crate::errors::BookError;

/// Read everything from `source` in pieces of `piece` bytes, up to `limit` in all.
pub fn read_all(
    mut source: impl Read,
    piece: usize,
    limit: usize,
    cancel: &Cancel,
) -> Result<Vec<u8>, BookError> {
    let mut buffer = Buffer::new(limit);
    let mut scratch = vec![0u8; piece.max(1)];
    loop {
        cancel.check()?;
        let read = source
            .read(&mut scratch)
            .map_err(|error| BookError::UnknownOutcome(format!("Reading failed: {error}.")))?;
        if read == 0 {
            break;
        }
        buffer.push(&scratch[..read])?;
    }
    let length = buffer.len();
    Ok(buffer.take(length).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stream_is_read_within_its_limit() {
        assert_eq!(
            read_all(&b"abcdef"[..], 2, 10, &Cancel::default()).unwrap(),
            b"abcdef"
        );
        assert!(read_all(&b"abcdef"[..], 2, 4, &Cancel::default()).is_err());
        let cancel = Cancel::default();
        cancel.cancel();
        assert!(read_all(&b"abc"[..], 2, 10, &cancel).is_err());
    }
}
