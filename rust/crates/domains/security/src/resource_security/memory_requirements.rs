//! Check a configured JSON response budget without allocating a second encoded response.

use std::{
    io::{self, Write},
    num::NonZeroUsize,
};

use serde_json::Value;
use vimbai_store::StoreError;

pub fn require_json_bytes(value: &Value, allowance: NonZeroUsize) -> Result<(), StoreError> {
    serde_json::to_writer(SizeBudget(allowance.get()), value).map_err(|_| {
        StoreError::Conflict("protected response exceeds the configured byte budget".into())
    })
}

struct SizeBudget(usize);

impl Write for SizeBudget {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0 = self
            .0
            .checked_sub(bytes.len())
            .ok_or_else(|| io::Error::other("protected response exceeds its byte budget"))?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn checks_the_actual_utf8_json_size() {
        let value = json!("é");
        assert!(require_json_bytes(&value, NonZeroUsize::new(4).unwrap()).is_ok());
        assert!(require_json_bytes(&value, NonZeroUsize::new(3).unwrap()).is_err());
    }
}
