//! The single view of a Book that every screen draws from, keyed to the Book the person may see. Two screens never
//! build their own.

use serde_json::{json, Value};

use crate::foundation::book::Book;

/// The view of a Book, for someone authorised to see it. Nobody else gets one.
pub fn projection(book: &Book, authorised: bool) -> Option<Value> {
    authorised.then(|| {
        json!({
            "book_id": book.descriptor.id.as_str(),
            "name": book.descriptor.name,
            "type": book.descriptor.classification.profile().map(|profile| profile.id()),
            "legacy_tier": book.legacy_tier(),
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_authorised_person_gets_the_view() {
        let book = Book::from_record(
            &json!({"id": "b", "name": "Stall", "tier": "business", "owner_user_id": "u"}),
        )
        .unwrap();
        assert!(projection(&book, false).is_none());
        let view = projection(&book, true).unwrap();
        assert_eq!(view["type"], Value::Null);
        assert_eq!(view["legacy_tier"], json!("business"));
    }
}
