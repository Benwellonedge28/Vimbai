//! Checking a structured part before it is used: it decodes, it is canonical, and it is an object with the fields asked
//! for. Absent, empty and zero are told apart.

use serde_json::Value;

use super::decoder;
use crate::errors::BookError;

pub fn object_with(bytes: &[u8], fields: &[&str]) -> Result<Value, BookError> {
    let value = decoder::decode(bytes)?;
    let map = value
        .as_object()
        .ok_or_else(|| BookError::InvalidDescriptor("A container part is an object.".into()))?;
    match fields.iter().find(|field| !map.contains_key(**field)) {
        Some(field) => Err(BookError::InvalidDescriptor(format!(
            "The part has no {field}."
        ))),
        None => Ok(value),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_zero_is_present_and_a_missing_field_is_not() {
        assert!(object_with(br#"{"count":0}"#, &["count"]).is_ok());
        assert!(object_with(br#"{"other":1}"#, &["count"]).is_err());
    }
}
