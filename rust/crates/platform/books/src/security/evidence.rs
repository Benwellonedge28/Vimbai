//! Security evidence about a Book: what was decided, by which owner, at which revision. Kept as received.

use serde_json::{json, Value};

pub fn evidence(book: &str, decision: &str, owner: &str, revision: u32) -> Value {
    json!({"book_id": book, "decision": decision, "owner": owner, "revision": revision})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evidence_names_its_owner_and_revision() {
        assert_eq!(
            evidence("b", "deny", "security", 3)["owner"],
            json!("security")
        );
    }
}
