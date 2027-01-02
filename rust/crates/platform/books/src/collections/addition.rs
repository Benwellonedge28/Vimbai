//! Adding a record to a collection: planned, then applied, then verified. Only then is it in the collection.

use super::collection::Collection;
use super::Change;
use crate::contracts::Stage;
use crate::errors::BookError;

pub fn apply(collection: &mut Collection, change: &Change) -> Result<(), BookError> {
    if change.collection != collection.id || change.binding.book != collection.book {
        return Err(BookError::Conflict(
            "This addition is for another collection.".into(),
        ));
    }
    if !change.in_effect() {
        return Err(BookError::UnknownOutcome(
            format!(
                "Adding {} is {:?}, not yet done.",
                change.record, change.stage
            )
            .to_lowercase(),
        ));
    }
    collection.records.insert(change.record.clone());
    collection.edition += 1;
    Ok(())
}

pub fn applied(mut change: Change) -> Change {
    change.stage = Stage::Applied;
    change.verified = true;
    change
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identity::BookId;

    #[test]
    fn a_planned_addition_changes_nothing() {
        let book = BookId::parse("b").unwrap();
        let mut receipts = Collection::new("receipts", &book, "u");
        let change = Change::new(&book, 1, "receipts", "r-1");
        assert!(apply(&mut receipts, &change).is_err());
        apply(&mut receipts, &applied(change)).unwrap();
        assert!(receipts.records.contains("r-1"));
        assert_eq!(receipts.edition, 2);
    }
}
