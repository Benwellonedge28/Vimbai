//! Entries that count on business days inside a window, as they were known at a recording cut. The cut is applied first, so an
//! earlier view never sees what was recorded after it.

use vimbai_common::dates::{on_or_after, on_or_before};

use crate::journal_read::journal_reader::JournalRecord;

pub fn effective<'a>(
    entries: &'a [JournalRecord],
    from: &str,
    until: &str,
    known_by: Option<&str>,
) -> Vec<&'a JournalRecord> {
    entries
        .iter()
        .filter(|entry| known_by.is_none_or(|cut| on_or_before(&entry.recorded, cut)))
        .filter(|entry| {
            on_or_after(&entry.effective, from) && on_or_before(&entry.effective, until)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal_read::journal_reader::from_rows;
    use serde_json::json;

    #[test]
    fn an_entry_recorded_later_is_not_seen_by_an_earlier_cut() {
        let rows = [
            json!({"id": "e", "status": "posted", "entry_date": "2026-01-02", "created_at": "2026-01-06", "lines": []}),
        ];
        let journal = from_rows("b", &rows).unwrap();
        assert!(effective(
            &journal.posted,
            "2026-01-02",
            "2026-01-02",
            Some("2026-01-03")
        )
        .is_empty());
        assert_eq!(
            effective(
                &journal.posted,
                "2026-01-02",
                "2026-01-02",
                Some("2026-01-07")
            )
            .len(),
            1
        );
    }
}
