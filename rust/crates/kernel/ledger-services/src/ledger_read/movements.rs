//! The movements inside a window, each kept with the line it came from, and their sum by currency. Amounts of different currencies are
//! never added together.

use std::collections::BTreeMap;

use vimbai_common::dates::{on_or_after, on_or_before};
use vimbai_common::Money;

use crate::ledger_read::ledger_entry::LedgerLine;
use crate::ledger_read::ledger_window::Window;

pub fn inside<'a>(lines: &'a [LedgerLine], window: &Window) -> Vec<&'a LedgerLine> {
    lines
        .iter()
        .filter(|line| {
            window
                .from
                .as_deref()
                .is_none_or(|first| on_or_after(&line.effective, first))
        })
        .filter(|line| {
            window
                .until
                .as_deref()
                .is_none_or(|last| on_or_before(&line.effective, last))
        })
        .collect()
}

pub fn by_currency(lines: &[&LedgerLine]) -> BTreeMap<String, (Money, Money)> {
    let mut totals: BTreeMap<String, (Money, Money)> = BTreeMap::new();
    for line in lines {
        let (debit, credit) = totals
            .remove(&line.currency)
            .unwrap_or_else(|| (Money::zero(), Money::zero()));
        totals.insert(
            line.currency.clone(),
            (debit.plus(&line.debit), credit.plus(&line.credit)),
        );
    }
    totals
}
