//! Metadata that must not leave a Book's protected parts: names, owners, amounts and members. Anything shown outside
//! is stripped of them.

use serde_json::Value;

const SENSITIVE: [&str; 5] = ["name", "owner", "amount", "member", "email"];

pub fn strip(value: &Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.iter()
                .filter(|(key, _)| {
                    !SENSITIVE
                        .iter()
                        .any(|word| key.to_lowercase().contains(word))
                })
                .map(|(key, inner)| (key.clone(), strip(inner)))
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.iter().map(strip).collect()),
        other => other.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn sensitive_fields_are_stripped_at_every_level() {
        let shown = strip(
            &json!({"book_id": "b", "owner_name": "Rudo", "parts": [{"amount": "10", "id": "p"}]}),
        );
        assert_eq!(shown, json!({"book_id": "b", "parts": [{"id": "p"}]}));
    }
}
