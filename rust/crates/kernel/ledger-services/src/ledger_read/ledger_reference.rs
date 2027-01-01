//! A ledger by its identity: the Book it belongs to and the account, or the whole Book for the general ledger. A name is not an
//! identity.

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum LedgerRef {
    General { book: String },
    Account { book: String, account: String },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_general_ledgers_of_two_books_are_two() {
        let one = LedgerRef::General { book: "L1".into() };
        let two = LedgerRef::General { book: "L2".into() };
        assert_ne!(one, two);
    }
}
