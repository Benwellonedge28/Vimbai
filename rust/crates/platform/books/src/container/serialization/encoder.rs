//! Encoding a structured part. Amounts are carried as text so no decimal is ever passed through a binary fraction.

use serde_json::Value;

use super::canonical;
use crate::errors::BookError;

pub fn encode(value: &Value) -> Result<Vec<u8>, BookError> {
    reject_binary_fractions(value)?;
    Ok(canonical::to_bytes(value))
}

/// A number with a fractional part is refused: amounts are written as text.
fn reject_binary_fractions(value: &Value) -> Result<(), BookError> {
    match value {
        Value::Number(number) if !number.is_i64() && !number.is_u64() => {
            Err(BookError::InvalidDescriptor(format!(
                "{number} would be stored as a binary fraction; write it as text."
            )))
        }
        Value::Array(items) => items.iter().try_for_each(reject_binary_fractions),
        Value::Object(map) => map.values().try_for_each(reject_binary_fractions),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_amount_as_a_fraction_is_refused() {
        assert!(encode(&json!({"amount": "10.25", "count": 3})).is_ok());
        assert!(encode(&serde_json::from_str::<Value>(r#"{"amount": 10.25}"#).unwrap()).is_err());
    }
}
