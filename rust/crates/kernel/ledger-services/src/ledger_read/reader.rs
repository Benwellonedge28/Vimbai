//! The journal turned into ledger lines for the accounts asked, with the journal's order kept. An empty ledger read from a journal
//! that was read is empty; a journal that could not be read is unavailable, which is not the same.

use crate::journal_read::journal_reader::{Journal, JournalRecord};
use crate::ledger_read::ledger_entry::LedgerLine;
use crate::ledger_read::ordering::order;

pub fn lines(journal: &Journal, account: Option<&str>) -> Vec<LedgerLine> {
    let position = |id: &str| {
        journal
            .posted
            .iter()
            .position(|entry: &JournalRecord| entry.reference.id == id)
            .unwrap_or(usize::MAX)
    };
    let mut lines: Vec<LedgerLine> = journal
        .posted
        .iter()
        .flat_map(|entry| {
            entry
                .lines
                .iter()
                .filter(move |line| account.is_none_or(|wanted| line.account == wanted))
                .map(move |line| LedgerLine {
                    entry: entry.reference.id.clone(),
                    line: line.ordinal,
                    effective: entry.effective.clone(),
                    account: line.account.clone(),
                    currency: line.currency.clone(),
                    debit: line.debit.clone(),
                    credit: line.credit.clone(),
                    description: entry.description.clone(),
                })
        })
        .collect();
    order(&mut lines, position);
    lines
}
