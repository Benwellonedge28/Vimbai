//! Limits on what decoding may produce, so a small container cannot expand to exhaust a device.

use crate::errors::BookError;

/// The most one chunk may decode to.
pub const MAX_DECODED_CHUNK: usize = 16 * 1024 * 1024;

pub fn within(decoded_length: usize) -> Result<(), BookError> {
    if decoded_length > MAX_DECODED_CHUNK {
        Err(BookError::BudgetExceeded(format!(
            "A chunk would decode to {decoded_length} bytes, above the limit."
        )))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_oversized_chunk_is_refused() {
        assert!(within(1024).is_ok());
        assert!(within(MAX_DECODED_CHUNK + 1).is_err());
    }
}
