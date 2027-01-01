//! A posted entry by its identity in its Book and the commitment it was posted under. An outside reference, such as an invoice number,
//! is a way to find it and never its identity.

use crate::foundation::identifiers::{BookId, EntryId};
use crate::integrity::digest::Digest;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JournalRef {
    pub book: BookId,
    pub entry: EntryId,
    pub commitment: Digest,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchKey {
    pub source: String,
    pub reference: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonicalisation::domain_separation::Purpose;

    #[test]
    fn the_same_entry_id_in_two_books_is_two_entries() {
        let commitment = Digest {
            purpose_code: Purpose::Journal.code(),
            bytes: [1; 32],
        };
        let here = JournalRef {
            book: BookId::new("b1").unwrap(),
            entry: EntryId::new("e1").unwrap(),
            commitment,
        };
        let there = JournalRef {
            book: BookId::new("b2").unwrap(),
            ..here.clone()
        };
        assert_ne!(here, there);
        let invoice = SearchKey {
            source: "invoicing".into(),
            reference: "INV-7".into(),
        };
        assert_eq!(invoice.reference, "INV-7");
    }
}
