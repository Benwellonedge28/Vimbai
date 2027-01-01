//! Each line is one debit or one credit above zero, in a currency, within the journal's six places.

use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;
use crate::monetary::precision::scale_constraints::within_journal_scale;

pub fn check(entry: &Entry) -> Result<(), LedgerError> {
    for (at, one) in entry.lines.iter().enumerate() {
        let line = at + 1;
        if one.debit.is_negative() || one.credit.is_negative() {
            return Err(LedgerError::NegativeAmount { line });
        }
        if one.debit.is_zero() == one.credit.is_zero() {
            return Err(LedgerError::LineNotSingleSided { line });
        }
        if one.currency.len() != 3 || !one.currency.chars().all(|c| c.is_ascii_uppercase()) {
            return Err(LedgerError::UnreadableCurrency { line });
        }
        if !within_journal_scale(&one.debit) || !within_journal_scale(&one.credit) {
            return Err(LedgerError::TooManyPlaces { line });
        }
    }
    Ok(())
}
