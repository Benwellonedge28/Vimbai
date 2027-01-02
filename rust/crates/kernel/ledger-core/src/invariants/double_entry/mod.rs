//! Every entry balances: at least two lines, each one a debit or a credit above zero, within six places, and in each currency the
//! debits equal the credits exactly.

pub mod balance;
pub mod compound_entries;
pub mod line_structure;
pub mod minimum_structure;
pub mod non_negative;

use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;

/// Every double-entry rule, in a fixed order, so the same entry is always refused for the same first reason.
pub fn check_double_entry(entry: &Entry) -> Result<(), LedgerError> {
    minimum_structure::check(entry)?;
    line_structure::check(entry)?;
    balance::check(entry)
}
