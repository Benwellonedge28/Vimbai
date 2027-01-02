//! Collections across a change of Book. A Sole Trader that becomes a Company keeps its own collections in its own
//! Book; the new Company's Book starts with none of them.

use super::collection::Collection;
use crate::foundation::identity::BookId;

pub fn carried(collections: &[Collection], into: &BookId) -> Vec<Collection> {
    collections
        .iter()
        .filter(|collection| collection.carry_into(into).is_ok())
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_company_starts_empty() {
        let trader = BookId::parse("trader").unwrap();
        let collections = [Collection::new("receipts", &trader, "rudo")];
        assert!(carried(&collections, &BookId::parse("company").unwrap()).is_empty());
        assert_eq!(carried(&collections, &trader).len(), 1);
    }
}
