//! An account's opening: its position at the end of the day before the window, in one currency, read at the same cut as the window.

use vimbai_common::dates::on_or_after;
use vimbai_common::Money;

use crate::ledger_read::ledger_entry::LedgerLine;
use crate::ledger_read::Window;

pub fn opening(lines: &[LedgerLine], window: &Window, currency: &str, debit_normal: bool) -> Money {
    let Some(first) = window.from.as_deref() else {
        return Money::zero();
    };
    lines
        .iter()
        .filter(|line| line.currency == currency && !on_or_after(&line.effective, first))
        .fold(Money::zero(), |total, line| {
            total.plus(&line.on_side(debit_normal))
        })
}
