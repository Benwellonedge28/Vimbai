//! History in ledger order: by position, then by id, whatever order it was fetched in.

use crate::journal_read::journal_reader::JournalRecord;

pub fn in_ledger_order(mut entries: Vec<JournalRecord>) -> Vec<JournalRecord> {
    entries.sort_by(|one, two| {
        one.recorded
            .cmp(&two.recorded)
            .then(one.reference.id.cmp(&two.reference.id))
    });
    entries
}
