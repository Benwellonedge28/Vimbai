//! A ledger a page at a time, continued from the last line's full key (entry and line), never from a page number.

use crate::ledger_read::ledger_entry::LedgerLine;

pub fn after<'a>(
    lines: &'a [LedgerLine],
    key: Option<(&str, u32)>,
    size: usize,
) -> Vec<&'a LedgerLine> {
    let start = key
        .and_then(|(entry, line)| {
            lines
                .iter()
                .position(|one| one.entry == entry && one.line == line)
                .map(|found| found + 1)
        })
        .unwrap_or(0);
    lines.iter().skip(start).take(size).collect()
}
