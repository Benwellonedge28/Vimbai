//! The order checks run in: each line's shape first, then currencies, then each currency's balance, then places. A later check is not run
//! on an entry an earlier one refused, and equal debits and credits never stand in for the others.

use crate::currency::balance_constraints::each_currency_balances;
use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;
use crate::monetary::precision::validation::check_places;
use crate::validation::financial::currencies::check_currencies;
use crate::validation::structural::journal::check_journal_shape;
use crate::validation::structural::lines::line_findings;

pub fn run(entry: &Entry) -> Result<(), LedgerError> {
    check_journal_shape(entry)?;
    if let Some((_, first)) = line_findings(entry).into_iter().next() {
        return Err(first);
    }
    check_currencies(entry)?;
    each_currency_balances(&entry.lines)?;
    check_places(entry)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn a_bad_line_is_reported_before_the_totals_are_looked_at() {
        let both = entry(
            "b",
            "e",
            vec![line("1", "cash", "5", "5"), line("2", "sales", "0", "0")],
        );
        assert!(matches!(
            run(&both),
            Err(LedgerError::LineNotSingleSided { .. })
        ));
        let fine = entry(
            "b",
            "e",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        assert!(run(&fine).is_ok());
    }
}
