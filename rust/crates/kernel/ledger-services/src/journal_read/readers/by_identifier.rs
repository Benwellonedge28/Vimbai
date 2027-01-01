//! An entry by its id. Not finding it in what was read says it is not in what was read, not that it was never written.

use crate::journal_read::journal_reader::JournalRecord;

pub fn by_id<'a>(entries: &'a [JournalRecord], id: &str) -> Option<&'a JournalRecord> {
    entries.iter().find(|entry| entry.reference.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal_read::journal_reader::from_rows;
    use serde_json::json;

    #[test]
    fn two_entries_described_alike_are_found_by_their_own_ids() {
        let rows = [
            json!({"id": "J1", "status": "posted", "description": "J", "created_at": "1", "lines": []}),
            json!({"id": "J2", "status": "posted", "description": "J", "created_at": "2", "lines": []}),
        ];
        let journal = from_rows("b", &rows).unwrap();
        assert_eq!(by_id(&journal.posted, "J2").unwrap().reference.id, "J2");
    }
}
