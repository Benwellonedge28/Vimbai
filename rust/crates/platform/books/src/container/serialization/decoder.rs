//! Decoding a structured part. Bytes that are not canonical are refused, so what was signed or hashed is what is read.

use serde_json::Value;

use super::canonical;
use crate::errors::BookError;

pub fn decode(bytes: &[u8]) -> Result<Value, BookError> {
    let value: Value = serde_json::from_slice(bytes).map_err(|error| {
        BookError::InvalidDescriptor(format!("A container part is not valid JSON: {error}."))
    })?;
    if canonical::to_bytes(&value) != bytes {
        return Err(BookError::InvalidDescriptor(
            "A container part is not in canonical form.".into(),
        ));
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn non_canonical_bytes_are_refused() {
        assert!(decode(br#"{"a":1,"b":2}"#).is_ok());
        assert!(decode(br#"{"b":2,"a":1}"#).is_err());
        assert!(decode(b"not json").is_err());
    }
}
