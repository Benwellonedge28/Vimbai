//! A reclassification moves an amount from one account to another in the same currency. It nets to zero and still changes accounts.

use crate::corrections::adjustment_journal::deltas;
use crate::journal_read::journal_reader::JournalRecord;

pub fn moves(entry: &JournalRecord) -> Vec<(String, String)> {
    let changes = deltas(entry);
    let from: Vec<&String> = changes
        .iter()
        .filter(|(_, amount)| amount.is_negative())
        .map(|(account, _)| account)
        .collect();
    let to: Vec<&String> = changes
        .iter()
        .filter(|(_, amount)| !amount.is_negative() && !amount.is_zero())
        .map(|(account, _)| account)
        .collect();
    from.iter()
        .flat_map(|one| to.iter().map(move |two| ((*one).clone(), (*two).clone())))
        .collect()
}
