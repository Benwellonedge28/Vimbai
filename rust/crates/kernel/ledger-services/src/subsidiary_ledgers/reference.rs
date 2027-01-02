//! A subsidiary ledger by its kind (customers, suppliers, staff), the Book it belongs to and the domain that keeps it.

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SubledgerRef {
    pub kind: String,
    pub book: String,
    pub owner: String,
}

impl SubledgerRef {
    pub fn new(kind: &str, book: &str, owner: &str) -> Self {
        Self {
            kind: kind.to_owned(),
            book: book.to_owned(),
            owner: owner.to_owned(),
        }
    }
}
