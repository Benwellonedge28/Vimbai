//! Taking a record out of a collection. The record itself stays in the Book; only its place in the collection goes.

use super::collection::Collection;
use super::Change;
use crate::errors::BookError;

pub fn apply(collection: &mut Collection, change: &Change) -> Result<(), BookError> {
    if change.collection != collection.id || !change.in_effect() {
        return Err(BookError::UnknownOutcome(
            "This removal is not in effect for this collection.".into(),
        ));
    }
    if collection.records.remove(&change.record) {
        collection.edition += 1;
    }
    Ok(())
}

/// Whether removing a record from a collection deletes it from the Book. It does not.
pub fn deletes_record() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::addition::applied;
    use crate::foundation::identity::BookId;

    #[test]
    fn removal_takes_it_out_of_the_collection_only() {
        let book = BookId::parse("b").unwrap();
        let mut receipts = super::super::collection::Collection::new("receipts", &book, "u");
        receipts.records.insert("r-1".into());
        apply(
            &mut receipts,
            &applied(Change::new(&book, 1, "receipts", "r-1")),
        )
        .unwrap();
        assert!(receipts.records.is_empty());
        assert!(!deletes_record());
    }
}
