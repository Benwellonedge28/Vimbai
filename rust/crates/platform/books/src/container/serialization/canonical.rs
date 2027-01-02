//! Canonical JSON: object keys in byte order at every level, no spaces. Two writers with the same content write the
//! same bytes.

use serde_json::{Map, Value};

/// The value with every object's keys sorted.
pub fn sorted(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let mut out = Map::new();
            for key in keys {
                out.insert(key.clone(), sorted(&map[key]));
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.iter().map(sorted).collect()),
        other => other.clone(),
    }
}

pub fn to_bytes(value: &Value) -> Vec<u8> {
    sorted(value).to_string().into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn key_order_does_not_change_the_bytes() {
        let one = json!({"b": 1, "a": {"d": 2, "c": 3}});
        let two = json!({"a": {"c": 3, "d": 2}, "b": 1});
        assert_eq!(to_bytes(&one), to_bytes(&two));
        assert_eq!(to_bytes(&one), br#"{"a":{"c":3,"d":2},"b":1}"#.to_vec());
    }
}
