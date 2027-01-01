//! The effects of a transaction are bound to its id and its Book, not to its title or its total. Effects claimed under another id or Book
//! are not its effects.

use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;

pub fn effects_of<'a>(
    operation: &str,
    book: &str,
    entries: &'a [Entry],
) -> Result<Vec<&'a Entry>, LedgerError> {
    let found: Vec<&Entry> = entries
        .iter()
        .filter(|one| one.operation.as_str() == operation && one.scope.book.as_str() == book)
        .collect();
    if found.is_empty() {
        return Err(LedgerError::UnknownOriginal {
            entry: operation.to_owned(),
        });
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn effects_are_found_by_operation_and_book_and_not_by_description() {
        let one = entry(
            "b",
            "e1",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        assert_eq!(
            effects_of("op-e1", "b", std::slice::from_ref(&one))
                .unwrap()
                .len(),
            1
        );
        assert!(effects_of("op-e1", "other", std::slice::from_ref(&one)).is_err());
        assert!(effects_of("Groceries", "b", &[one]).is_err());
    }
}
