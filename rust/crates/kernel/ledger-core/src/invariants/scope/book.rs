//! Every line of an ordinary entry is in the entry's Book.

use crate::foundation::errors::LedgerError;
use crate::foundation::scope::LedgerScope;
use crate::model::entry::Entry;

pub fn check_book(book: &LedgerScope, entry: &Entry) -> Result<(), LedgerError> {
    book.require(&entry.scope)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line, scope};

    #[test]
    fn an_entry_of_another_book_is_refused() {
        let one = entry(
            "b",
            "e",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        assert!(check_book(&scope("b"), &one).is_ok());
        assert!(check_book(&scope("c"), &one).is_err());
    }
}
