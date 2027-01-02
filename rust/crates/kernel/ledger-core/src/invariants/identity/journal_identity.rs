//! An entry's identity is its Book and its id together. A number printed on a voucher is not its identity.

use crate::foundation::identifiers::{BookId, EntryId};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct JournalIdentity {
    pub book: BookId,
    pub entry: EntryId,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_id_in_two_books_is_two_entries() {
        let at = |book: &str| JournalIdentity {
            book: BookId::new(book).unwrap(),
            entry: EntryId::new("e1").unwrap(),
        };
        assert_ne!(at("b1"), at("b2"));
        assert_eq!(at("b1"), at("b1"));
    }
}
