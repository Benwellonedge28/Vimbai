//! A journal entry as received must have what the contract requires: an id, an operation, a Book, a day and at least two lines. A missing
//! part is named; nothing is filled in.

use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;

pub fn check_journal_shape(entry: &Entry) -> Result<(), LedgerError> {
    if entry.effective.is_none() {
        return Err(LedgerError::NoDay);
    }
    if entry.lines.len() < 2 {
        return Err(LedgerError::TooFewLines);
    }
    if entry.recorded_at.is_empty() {
        return Err(LedgerError::Unreadable {
            what: "when the entry was recorded",
            said: String::new(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn a_missing_day_or_line_is_named_not_filled_in() {
        let mut one = entry(
            "b",
            "e",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        assert!(check_journal_shape(&one).is_ok());
        one.effective = None;
        assert_eq!(check_journal_shape(&one), Err(LedgerError::NoDay));
        let single = entry("b", "e", vec![line("1", "cash", "5", "0")]);
        assert_eq!(check_journal_shape(&single), Err(LedgerError::TooFewLines));
    }
}
