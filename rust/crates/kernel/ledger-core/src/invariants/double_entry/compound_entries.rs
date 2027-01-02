//! An entry may have many lines; it balances when its sides are equal, and every line keeps its own identity. Two equal lines are never
//! merged into one.

use crate::foundation::errors::LedgerError;
use crate::invariants::double_entry::check_double_entry;
use crate::invariants::identity::line_identity::check_line_ids;
use crate::model::entry::Entry;

pub fn check(entry: &Entry) -> Result<(), LedgerError> {
    check_line_ids(entry)?;
    check_double_entry(entry)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn five_lines_balance_and_two_equal_lines_stay_two() {
        let many = entry(
            "b",
            "e",
            vec![
                line("1", "rent", "2", "0"),
                line("2", "rent", "2", "0"),
                line("3", "power", "1", "0"),
                line("4", "cash", "0", "4"),
                line("5", "bank", "0", "1"),
            ],
        );
        assert!(check(&many).is_ok());
        assert_eq!(many.lines.len(), 5);
    }
}
