//! Moving a Book record to the current schema. Its tier field is carried exactly: an older Nonprofit stays Nonprofit
//! in history and is never relabelled.

use serde_json::Value;

pub fn migrate(record: &Value) -> Value {
    let mut migrated = record.clone();
    if let Some(map) = migrated.as_object_mut() {
        if let Some(tier) = record.get("tier").cloned() {
            map.insert("legacy_tier".into(), tier);
        }
        map.entry("schema_version").or_insert(Value::from(2));
    }
    migrated
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_nonprofit_stays_a_nonprofit() {
        let migrated = migrate(&json!({"id": "b", "tier": "nonprofit"}));
        assert_eq!(migrated["tier"], json!("nonprofit"));
        assert_eq!(migrated["legacy_tier"], json!("nonprofit"));
        assert!(migrated.get("book_type").is_none());
    }
}
