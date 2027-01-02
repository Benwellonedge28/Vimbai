//! A ledger as it could be read on an earlier recording day: the journal cut at that day first, then the window applied, so nothing
//! recorded later leaks into it.

use vimbai_common::dates::on_or_before;

use crate::journal_read::journal_reader::Journal;

pub fn as_recorded_by(journal: &Journal, cut: &str) -> Journal {
    Journal {
        posted: journal
            .posted
            .iter()
            .filter(|entry| on_or_before(&entry.recorded, cut))
            .cloned()
            .collect(),
        pending: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal_read::journal_reader::from_rows;
    use serde_json::json;

    #[test]
    fn an_entry_recorded_after_the_cut_is_not_in_the_ledger_of_the_cut() {
        let rows = [
            json!({"id": "a", "status": "posted", "entry_date": "2026-01-05", "created_at": "2026-01-05", "lines": []}),
            json!({"id": "b", "status": "posted", "entry_date": "2026-01-06", "created_at": "2026-02-01", "lines": []}),
        ];
        let journal = from_rows("b", &rows).unwrap();
        assert_eq!(as_recorded_by(&journal, "2026-01-31").posted.len(), 1);
    }
}
