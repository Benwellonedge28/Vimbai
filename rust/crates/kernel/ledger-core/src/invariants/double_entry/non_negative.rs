//! Debit and credit amounts are never negative: a line's direction is which side carries the amount, not its sign.

use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;

pub fn check(entry: &Entry) -> Result<(), LedgerError> {
    match entry
        .lines
        .iter()
        .position(|one| one.debit.is_negative() || one.credit.is_negative())
    {
        Some(line) => Err(LedgerError::NegativeAmount { line }),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn a_negative_debit_is_refused_even_when_the_entry_balances() {
        let fine = entry(
            "b",
            "e",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        assert!(check(&fine).is_ok());
        let turned = entry(
            "b",
            "e",
            vec![line("1", "cash", "-5", "0"), line("2", "sales", "-5", "0")],
        );
        assert_eq!(check(&turned), Err(LedgerError::NegativeAmount { line: 0 }));
    }
}
