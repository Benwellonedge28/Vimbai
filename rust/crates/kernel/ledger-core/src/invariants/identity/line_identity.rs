//! Lines are told apart by their ids within their entry, so two lines with equal figures are still two. One id on two different lines is
//! refused.

use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;

pub fn check_line_ids(entry: &Entry) -> Result<(), LedgerError> {
    for (at, one) in entry.lines.iter().enumerate() {
        if entry.lines[..at].iter().any(|earlier| earlier.id == one.id) {
            return Err(LedgerError::DuplicateKey {
                key: one.id.to_string(),
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn two_equal_lines_need_two_ids() {
        let fine = entry(
            "b",
            "e",
            vec![
                line("1", "cash", "5", "0"),
                line("2", "cash", "5", "0"),
                line("3", "sales", "0", "10"),
            ],
        );
        assert!(check_line_ids(&fine).is_ok());
        let clash = entry(
            "b",
            "e",
            vec![
                line("1", "cash", "5", "0"),
                line("1", "cash", "5", "0"),
                line("3", "sales", "0", "10"),
            ],
        );
        assert!(check_line_ids(&clash).is_err());
    }
}
