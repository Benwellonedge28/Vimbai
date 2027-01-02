//! Writing a container to any `Write`, chunk by chunk, checking for cancellation between chunks and hashing as it goes.

use std::io::Write;

use sha2::{Digest, Sha256};

use super::cancellation::Cancel;
use crate::errors::BookError;

pub struct StreamWriter<W: Write> {
    out: W,
    hasher: Sha256,
    written: usize,
    cancel: Cancel,
}

impl<W: Write> StreamWriter<W> {
    pub fn new(out: W, cancel: Cancel) -> Self {
        StreamWriter {
            out,
            hasher: Sha256::new(),
            written: 0,
            cancel,
        }
    }

    pub fn write_chunk(&mut self, bytes: &[u8]) -> Result<(), BookError> {
        self.cancel.check()?;
        self.out
            .write_all(bytes)
            .map_err(|error| BookError::UnknownOutcome(format!("Writing failed: {error}.")))?;
        self.hasher.update(bytes);
        self.written += bytes.len();
        Ok(())
    }

    /// Write the trailer and hand back the destination and the byte count.
    pub fn finish(mut self) -> Result<(W, usize), BookError> {
        self.cancel.check()?;
        let digest: String = self
            .hasher
            .finalize_reset()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        self.out
            .write_all(digest.as_bytes())
            .map_err(|error| BookError::UnknownOutcome(format!("Writing failed: {error}.")))?;
        Ok((self.out, self.written + digest.len()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::integrity::container_integrity;

    #[test]
    fn a_streamed_container_matches_one_written_whole() {
        let mut writer = StreamWriter::new(Vec::new(), Cancel::default());
        writer.write_chunk(b"VBOOK\0").unwrap();
        writer.write_chunk(b"rest").unwrap();
        let (bytes, count) = writer.finish().unwrap();
        assert_eq!(count, bytes.len());
        assert_eq!(container_integrity::check(&bytes).unwrap(), b"VBOOK\0rest");
    }
}
