//! Every amount of an entry is checked for places before anything else uses it, and the first line that breaks the rule is named.

use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;
use crate::monetary::precision::scale_constraints::within_journal_scale;

pub fn check_places(entry: &Entry) -> Result<(), LedgerError> {
    match entry
        .lines
        .iter()
        .position(|one| !within_journal_scale(&one.debit) || !within_journal_scale(&one.credit))
    {
        Some(at) => Err(LedgerError::TooManyPlaces { line: at + 1 }),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn the_first_line_with_a_seventh_place_is_named() {
        let bad = entry(
            "b",
            "e",
            vec![
                line("1", "cash", "1", "0"),
                line("2", "sales", "0", "1.0000001"),
            ],
        );
        assert_eq!(
            check_places(&bad),
            Err(LedgerError::TooManyPlaces { line: 2 })
        );
        let fine = entry(
            "b",
            "e",
            vec![
                line("1", "cash", "1.000001", "0"),
                line("2", "sales", "0", "1.000001"),
            ],
        );
        assert!(check_places(&fine).is_ok());
    }
}
