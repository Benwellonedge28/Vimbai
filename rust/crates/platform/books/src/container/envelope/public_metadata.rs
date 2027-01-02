//! What the envelope shows without unlocking: enough to recognise the container and its Book, nothing of its contents.

use serde_json::{json, Value};

pub fn public(container_id: &str, book_id: &str, taken_at: &str) -> Value {
    json!({"container_id": container_id, "book_id": book_id, "taken_at": taken_at})
}

/// Keys that must never appear in public metadata.
pub fn leaks(value: &Value) -> bool {
    value.as_object().is_some_and(|map| {
        map.keys().any(|key| {
            ["name", "owner", "amount", "members"]
                .iter()
                .any(|private| key.contains(private))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_metadata_carries_nothing_private() {
        assert!(!leaks(&public("vbook-1", "b", "t")));
        assert!(leaks(&json!({"owner_name": "x"})));
    }
}
