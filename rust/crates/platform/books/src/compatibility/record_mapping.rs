//! How an older record maps to the Books engine's record: the same id, the same Book and the same owner. Two mappings
//! with the same number of rows and different owners are different mappings.

use serde_json::Value;

/// The identity a record carries across a migration: its id, its Book and its owner.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Identity {
    pub id: String,
    pub book: String,
    pub owner: String,
}

pub fn identity(record: &Value) -> Identity {
    let text = |key: &str| {
        record
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let owner = match text("owner_user_id") {
        owner if owner.is_empty() => text("created_by"),
        owner => owner,
    };
    let book = match text("book_id") {
        book if book.is_empty() => text("id"),
        book => book,
    };
    Identity {
        id: text("id"),
        book,
        owner,
    }
}

/// Whether a record and its migrated copy are the same record: every part of the identity matches.
pub fn maps_exactly(source: &Value, copy: &Value) -> bool {
    identity(source) == identity(copy)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_same_id_under_another_owner_is_not_the_same_record() {
        let source = json!({"id": "b", "created_by": "rudo"});
        assert!(maps_exactly(
            &source,
            &json!({"id": "b", "owner_user_id": "rudo"})
        ));
        assert!(!maps_exactly(
            &source,
            &json!({"id": "b", "owner_user_id": "tariro"})
        ));
    }
}
