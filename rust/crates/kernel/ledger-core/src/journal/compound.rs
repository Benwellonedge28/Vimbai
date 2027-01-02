//! An entry with many lines on each side. It is accepted when every currency balances on its own; the number of lines on each side does
//! not matter.

use crate::currency::balance_constraints::each_currency_balances;
use crate::foundation::errors::LedgerError;
use crate::invariants::double_entry::check_double_entry;
use crate::model::entry::Entry;

pub fn check_compound(entry: &Entry) -> Result<(), LedgerError> {
    check_double_entry(entry)?;
    each_currency_balances(&entry.lines)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn three_debits_against_two_credits_balance_when_the_sums_agree() {
        let split = entry(
            "b",
            "e",
            vec![
                line("1", "rent", "3", "0"),
                line("2", "power", "2", "0"),
                line("3", "water", "1", "0"),
                line("4", "cash", "0", "4"),
                line("5", "bank", "0", "2"),
            ],
        );
        assert!(check_compound(&split).is_ok());
        let short = entry(
            "b",
            "e",
            vec![
                line("1", "rent", "3", "0"),
                line("2", "power", "2", "0"),
                line("4", "cash", "0", "4"),
            ],
        );
        assert!(check_compound(&short).is_err());
    }
}
