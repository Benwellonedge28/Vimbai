//! The list of Books an administrator looks after. A Book whose owner is not known shows as unresolved; it is never
//! filled in with another Book's owner.

use serde_json::{json, Value};

/// One line of the inventory for a Book and the owner Tenancy gave, if any.
pub fn line(book: &str, owner: Option<&str>) -> Value {
    match owner {
        Some(owner) => json!({"book": book, "owner": owner, "ownership": "resolved"}),
        None => json!({"book": book, "owner": Value::Null, "ownership": "unresolved"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_owner_is_shown_as_unknown() {
        assert_eq!(line("b", None)["ownership"], json!("unresolved"));
        assert_eq!(line("b", Some("rudo"))["owner"], json!("rudo"));
    }
}
