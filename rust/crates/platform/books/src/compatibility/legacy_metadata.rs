//! Older Book metadata (the key-value pairs a Book's devices share), joined to its Book by id. A tier value nobody
//! recognises is kept as it was, and matching counts never stand in for matching owners.

use serde_json::Value;

use super::legacy_tiers::{self, LegacyTier};

/// A metadata row's Book and key, the join the migration has to keep.
pub fn join_key(row: &Value) -> (String, String) {
    let text = |key: &str| {
        row.get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    (text("book_id"), text("key"))
}

/// The tier a Book's metadata states, kept unresolved when it is not one of the five.
pub fn stated_tier(value: &str) -> LegacyTier {
    legacy_tiers::read(value)
}

/// Whether two sets of metadata rows join the same Books to the same keys, row for row.
pub fn same_joins(source: &[Value], copy: &[Value]) -> bool {
    let mut left: Vec<(String, String)> = source.iter().map(join_key).collect();
    let mut right: Vec<(String, String)> = copy.iter().map(join_key).collect();
    left.sort();
    right.sort();
    left == right
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn two_rows_on_the_wrong_books_do_not_pass_as_the_same_two_rows() {
        let source = [
            json!({"book_id": "a", "key": "settings"}),
            json!({"book_id": "b", "key": "theme"}),
        ];
        let swapped = [
            json!({"book_id": "b", "key": "settings"}),
            json!({"book_id": "a", "key": "theme"}),
        ];
        assert!(!same_joins(&source, &swapped));
        assert!(same_joins(&source, &source.clone()));
        assert_eq!(
            stated_tier("cooperative"),
            LegacyTier::Other("cooperative".into())
        );
    }
}
