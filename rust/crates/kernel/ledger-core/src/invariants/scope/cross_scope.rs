//! An entry that moves money between Books is two entries, one in each, linked by a reference both carry. No single entry holds lines of
//! two Books.

use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;

pub fn check_pair(first: &Entry, second: &Entry, link: &str) -> Result<(), LedgerError> {
    if first.scope == second.scope {
        return Err(LedgerError::ScopeMismatch {
            expected: "two Books".into(),
            found: first.scope.book.to_string(),
        });
    }
    if first.reference.as_deref() != Some(link) || second.reference.as_deref() != Some(link) {
        return Err(LedgerError::UnknownOriginal {
            entry: link.to_owned(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn a_transfer_between_books_is_two_linked_entries_in_two_books() {
        let mut out = entry(
            "b1",
            "e1",
            vec![
                line("1", "due-from-b2", "5", "0"),
                line("2", "cash", "0", "5"),
            ],
        );
        let mut into = entry(
            "b2",
            "e1",
            vec![
                line("1", "cash", "5", "0"),
                line("2", "due-to-b1", "0", "5"),
            ],
        );
        out.reference = Some("T-1".into());
        into.reference = Some("T-1".into());
        assert!(check_pair(&out, &into, "T-1").is_ok());
        assert!(check_pair(&out, &out, "T-1").is_err());
        into.reference = None;
        assert!(check_pair(&out, &into, "T-1").is_err());
    }
}
