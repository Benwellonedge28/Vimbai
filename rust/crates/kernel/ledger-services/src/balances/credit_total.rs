//! Every credit to an account in one currency, added exactly.

use vimbai_common::Money;

use crate::ledger_read::ledger_entry::LedgerLine;

pub fn credits(lines: &[&LedgerLine], currency: &str) -> Money {
    lines
        .iter()
        .filter(|line| line.currency == currency)
        .fold(Money::zero(), |total, line| total.plus(&line.credit))
}
