//! Showing an older Book during and after migration: its history is shown as it was, marked unresolved where its
//! profile is, and the old Book is never deleted to make room for the new view.

use serde_json::{json, Value};

use super::legacy_book;

/// How an older Book is listed while its profile is unresolved: all of it, with its state said.
pub fn listed(record: &Value) -> Value {
    match legacy_book::read(record) {
        Ok(book) => json!({
            "id": book.descriptor.id.as_str(),
            "name": book.descriptor.name,
            "resolved": book.descriptor.classification.profile().is_some(),
            "legacy_tier": book.legacy_tier(),
            "kept": true,
        }),
        // a record this engine cannot read is still listed, as it is
        Err(_) => json!({"record": record, "resolved": false, "kept": true}),
    }
}

/// Whether migrating a Book removes the old record. Never.
pub fn removes_old_record() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unresolved_book_is_listed_whole_and_never_removed() {
        let shown =
            listed(&json!({"id": "b", "name": "Stall", "tier": "business", "owner_user_id": "u"}));
        assert_eq!(shown["resolved"], json!(false));
        assert_eq!(shown["legacy_tier"], json!("business"));
        assert_eq!(listed(&json!({"name": "no id"}))["kept"], json!(true));
        assert!(!removes_old_record());
    }
}
