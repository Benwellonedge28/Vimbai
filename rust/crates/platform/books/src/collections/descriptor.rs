//! How a collection describes itself: its id, the Book's type label at the cut it was taken, its record count and its
//! index edition. Reading an older label reads the label; it moves no record.

use serde_json::{json, Value};

use super::collection::Collection;
use crate::container::format::profile;
use crate::foundation::book_type::Classification;

pub fn describe(collection: &Collection, at_cut: &Classification) -> Value {
    json!({
        "id": collection.id,
        "book_id": collection.book.as_str(),
        "type_at_cut": profile::write(at_cut),
        "records": collection.records.len(),
        "edition": collection.edition,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identity::BookId;

    #[test]
    fn an_old_label_is_read_as_it_was() {
        let collection = Collection::new("receipts", &BookId::parse("b").unwrap(), "u");
        let described = describe(
            &collection,
            &Classification::Unresolved {
                legacy_tier: Some("group".into()),
            },
        );
        assert_eq!(described["type_at_cut"]["legacy_tier"], json!("group"));
    }
}
