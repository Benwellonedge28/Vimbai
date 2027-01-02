//! The one order the journal is read in: by when each entry was recorded, then by its id, and lines by their number. Dates alone
//! tie; the recording order and the id never do.

use crate::journal_read::journal_reader::JournalRecord;

pub fn order(entries: &mut [JournalRecord]) {
    entries.sort_by(|one, two| {
        one.recorded
            .cmp(&two.recorded)
            .then(one.reference.id.cmp(&two.reference.id))
    });
}

/// The key an entry sorts by, which a cursor carries.
pub fn key(entry: &JournalRecord) -> (String, String) {
    (entry.recorded.clone(), entry.reference.id.clone())
}

#[cfg(test)]
mod tests {
    use crate::journal_read::journal_reader::from_rows;
    use serde_json::json;

    #[test]
    fn entries_of_one_day_are_ordered_by_recording_then_id() {
        let rows = [
            json!({"id": "b", "status": "posted", "entry_date": "2026-01-01", "created_at": "t1", "lines": []}),
            json!({"id": "a", "status": "posted", "entry_date": "2026-01-01", "created_at": "t1", "lines": []}),
            json!({"id": "c", "status": "posted", "entry_date": "2026-01-01", "created_at": "t0", "lines": []}),
        ];
        let journal = from_rows("b", &rows).unwrap();
        let ids: Vec<&str> = journal
            .posted
            .iter()
            .map(|one| one.reference.id.as_str())
            .collect();
        assert_eq!(ids, vec!["c", "a", "b"]);
    }
}
