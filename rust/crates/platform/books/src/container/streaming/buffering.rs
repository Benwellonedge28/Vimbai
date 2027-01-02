//! A bounded buffer: it takes bytes up to its limit and refuses more, so a stream cannot grow without end.

use crate::errors::BookError;

#[derive(Debug)]
pub struct Buffer {
    bytes: Vec<u8>,
    limit: usize,
}

impl Buffer {
    pub fn new(limit: usize) -> Self {
        Buffer {
            bytes: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, more: &[u8]) -> Result<(), BookError> {
        if self.bytes.len() + more.len() > self.limit {
            return Err(BookError::BudgetExceeded(format!(
                "The buffer holds at most {} bytes.",
                self.limit
            )));
        }
        self.bytes.extend_from_slice(more);
        Ok(())
    }

    /// Take out the first `count` bytes, if that many are held.
    pub fn take(&mut self, count: usize) -> Option<Vec<u8>> {
        (self.bytes.len() >= count).then(|| self.bytes.drain(..count).collect())
    }

    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_buffer_refuses_past_its_limit() {
        let mut buffer = Buffer::new(4);
        buffer.push(b"abc").unwrap();
        assert!(buffer.push(b"de").is_err());
        assert_eq!(buffer.take(2).unwrap(), b"ab");
        assert!(buffer.take(5).is_none());
        assert_eq!(buffer.len(), 1);
    }
}
