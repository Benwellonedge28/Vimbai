//! The identities an entry carries are present and well formed: its id, its operation, and each line's id and account. Checked before
//! anything reads the entry's figures.

use crate::foundation::errors::LedgerError;
use crate::invariants::identity::line_identity::check_line_ids;
use crate::model::entry::Entry;

pub fn check_identifiers(entry: &Entry) -> Result<(), LedgerError> {
    if entry.id.as_str().is_empty() || entry.operation.as_str().is_empty() {
        return Err(LedgerError::Unreadable {
            what: "an entry and operation id",
            said: String::new(),
        });
    }
    check_line_ids(entry)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn an_entry_with_two_lines_sharing_an_id_fails_the_structural_check() {
        let fine = entry(
            "b",
            "e",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        assert!(check_identifiers(&fine).is_ok());
        let clash = entry(
            "b",
            "e",
            vec![line("1", "cash", "5", "0"), line("1", "sales", "0", "5")],
        );
        assert!(check_identifiers(&clash).is_err());
    }
}
