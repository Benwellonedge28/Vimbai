//! A reclassification takes from one account exactly what it gives another, in the same currency. It never converts between currencies.

use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;

pub fn check_reclassification(entry: &Entry, from: &str, to: &str) -> Result<(), LedgerError> {
    let (Some(out), Some(into)) = (
        entry.lines.iter().find(|one| one.account.as_str() == from),
        entry.lines.iter().find(|one| one.account.as_str() == to),
    ) else {
        return Err(LedgerError::CoverageMismatch);
    };
    if out.currency != into.currency {
        return Err(LedgerError::Unbalanced {
            currency: into.currency.clone(),
        });
    }
    if out.credit != into.debit
        || !out.debit.is_zero()
        || !into.credit.is_zero()
        || entry.lines.len() != 2
    {
        return Err(LedgerError::CoverageMismatch);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn what_leaves_one_account_arrives_in_the_other_in_the_same_currency() {
        let moved = entry(
            "b",
            "e",
            vec![
                line("1", "travel", "0", "40"),
                line("2", "training", "40", "0"),
            ],
        );
        assert!(check_reclassification(&moved, "travel", "training").is_ok());
        let mut euro = line("2", "training", "40", "0");
        euro.currency = "EUR".into();
        assert!(check_reclassification(
            &entry("b", "e", vec![line("1", "travel", "0", "40"), euro]),
            "travel",
            "training"
        )
        .is_err());
        assert!(check_reclassification(&moved, "travel", "rent").is_err());
    }
}
