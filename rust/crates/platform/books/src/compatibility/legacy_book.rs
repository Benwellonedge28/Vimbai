//! An older Book's record, read through the Books engine. Its own id is kept whatever becomes of its profile.

use serde_json::Value;

use crate::errors::BookError;
use crate::foundation::book::Book;

/// The Book an older record describes, with the id it was written with.
pub fn read(record: &Value) -> Result<Book, BookError> {
    Book::from_record(record)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_native_id_is_kept_while_the_profile_is_unresolved() {
        let book =
            read(&json!({"id": "18f6-book", "tier": "group", "owner_user_id": "u"})).unwrap();
        assert_eq!(book.descriptor.id.as_str(), "18f6-book");
        assert_eq!(book.descriptor.classification.profile(), None);
    }
}
