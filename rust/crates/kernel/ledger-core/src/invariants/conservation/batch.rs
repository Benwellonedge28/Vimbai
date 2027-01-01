//! A batch of entries conserves money when each entry does, in each money, within one Book. A deficit in one entry is never covered by a
//! surplus in another.

use crate::currency::balance_constraints::each_currency_balances;
use crate::foundation::errors::LedgerError;
use crate::foundation::scope::LedgerScope;
use crate::model::entry::Entry;

pub fn check_batch(book: &LedgerScope, batch: &[Entry]) -> Result<(), LedgerError> {
    for one in batch {
        book.require(&one.scope)?;
        each_currency_balances(&one.lines)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line, scope};

    #[test]
    fn two_unbalanced_entries_that_offset_each_other_are_still_refused() {
        let short = entry(
            "b",
            "e1",
            vec![line("1", "cash", "10", "0"), line("2", "sales", "0", "9")],
        );
        let long = entry(
            "b",
            "e2",
            vec![line("1", "cash", "9", "0"), line("2", "sales", "0", "10")],
        );
        assert!(check_batch(&scope("b"), &[short, long]).is_err());
        let fine = entry(
            "b",
            "e3",
            vec![line("1", "cash", "9", "0"), line("2", "sales", "0", "9")],
        );
        assert!(check_batch(&scope("b"), std::slice::from_ref(&fine)).is_ok());
        assert!(check_batch(&scope("other"), &[fine]).is_err());
    }
}
