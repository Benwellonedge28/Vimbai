//! The answer older apps read for a Book keeps its shape: the tier field is there and is what was stored. An unresolved
//! Business stays Business on the wire; it is never relabelled Company.

use serde_json::{json, Value};

/// The fields an older app reads, from a stored record, with the new type beside them rather than instead of them.
pub fn legacy_answer(record: &Value) -> Value {
    let text = |key: &str| record.get(key).and_then(Value::as_str).unwrap_or_default();
    json!({
        "id": text("id"),
        "name": text("name"),
        "tier": text("tier"),
        "book_type": record.get("book_type").cloned().unwrap_or(Value::Null),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unresolved_business_is_still_business() {
        let answer = legacy_answer(&json!({"id": "b", "name": "Stall", "tier": "business"}));
        assert_eq!(answer["tier"], json!("business"));
        assert_eq!(answer["book_type"], Value::Null);
    }
}
