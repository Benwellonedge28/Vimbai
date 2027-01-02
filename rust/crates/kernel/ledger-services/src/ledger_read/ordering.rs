//! A ledger's lines in the journal's own order, then by line number, so two lines of the same day always come in the same order.

use crate::ledger_read::ledger_entry::LedgerLine;

pub fn order(lines: &mut [LedgerLine], sequence: impl Fn(&str) -> usize) {
    lines.sort_by(|one, two| {
        sequence(&one.entry)
            .cmp(&sequence(&two.entry))
            .then(one.line.cmp(&two.line))
    });
}
