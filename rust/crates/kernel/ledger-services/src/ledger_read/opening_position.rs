//! Where an account stood at the end of the day before a window: every posted movement dated before it. A Book with no movements
//! before the window opens at zero because it had none, and says it read them all.

use vimbai_common::dates::on_or_after;
use vimbai_common::Money;

use crate::ledger_read::ledger_entry::LedgerLine;

pub fn opening(lines: &[LedgerLine], first_day: Option<&str>, debit_normal: bool) -> Money {
    let Some(first) = first_day else {
        return Money::zero();
    };
    lines
        .iter()
        .filter(|line| !on_or_after(&line.effective, first))
        .fold(Money::zero(), |total, line| {
            total.plus(&line.on_side(debit_normal))
        })
}
