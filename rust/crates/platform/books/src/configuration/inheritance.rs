//! Settings a Book takes from its organisation. Display settings may be inherited; a plan's entitlement is never
//! inherited from another Book because the same person owns both.

/// Settings a Book may take from elsewhere.
const INHERITABLE: [&str; 4] = ["week_starts_on", "date_format", "number_format", "language"];

/// The settings a Book inherits from `parent`, keeping its own where it has them.
pub fn inherit(own: &serde_json::Value, parent: &serde_json::Value) -> serde_json::Value {
    let mut merged = own.clone();
    if let (Some(merged), Some(parent)) = (merged.as_object_mut(), parent.as_object()) {
        for key in INHERITABLE {
            if let (false, Some(value)) = (merged.contains_key(key), parent.get(key)) {
                merged.insert(key.to_owned(), value.clone());
            }
        }
    }
    merged
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_shared_owner_passes_on_display_not_entitlement() {
        let parent = json!({"language": "pt", "entitlements": ["payroll"]});
        let inherited = inherit(&json!({}), &parent);
        assert_eq!(inherited, json!({"language": "pt"}));
        assert_eq!(
            inherit(&json!({"language": "fr"}), &parent)["language"],
            json!("fr")
        );
    }
}
