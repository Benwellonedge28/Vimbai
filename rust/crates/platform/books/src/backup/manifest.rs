//! One backup's manifest: the Book, its type or tier exactly as it was, its lineage, and the container that holds it.
//! It is evidence of history, whatever the Book's plan or access is today.

use serde_json::{json, Value};

use crate::container::format::profile;
use crate::foundation::book_type::Classification;
use crate::foundation::identity::BookId;

pub fn manifest(
    book: &BookId,
    classification: &Classification,
    lineage: &[BookId],
    container_id: &str,
) -> Value {
    json!({
        "book_id": book.as_str(),
        "type": profile::write(classification),
        "lineage": lineage.iter().map(BookId::as_str).collect::<Vec<_>>(),
        "container_id": container_id,
        "enables": {"sync": false, "writer": false, "access": false},
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_backup_keeps_the_tier_and_enables_nothing() {
        let book = BookId::parse("b").unwrap();
        let made = manifest(
            &book,
            &Classification::Unresolved {
                legacy_tier: Some("nonprofit".into()),
            },
            &[],
            "vbook-1",
        );
        assert_eq!(made["type"]["legacy_tier"], json!("nonprofit"));
        assert_eq!(made["enables"]["writer"], json!(false));
    }
}
