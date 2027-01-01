//! The position after each movement, in order. A position is given only up to the first gap: past it, nothing is known.

use vimbai_common::Money;

use crate::ledger_read::ledger_entry::LedgerLine;

pub fn running(
    opening: &Money,
    lines: &[&LedgerLine],
    debit_normal: bool,
    gap_after: Option<usize>,
) -> Vec<Option<Money>> {
    let mut position = opening.clone();
    lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            if gap_after.is_some_and(|gap| index >= gap) {
                return None;
            }
            position = position.plus(&line.on_side(debit_normal));
            Some(position.clone())
        })
        .collect()
}
