//! The posted entries recorded by the cut, then, of those, the ones whose business day falls in the window.

use crate::journal_read::journal_reader::{Journal, JournalRecord};
use crate::temporal::recorded_time::known_by;
use crate::temporal::request::TemporalRequest;

pub fn visible<'a>(
    journal: &'a Journal,
    asked: &'a TemporalRequest,
) -> impl Iterator<Item = &'a JournalRecord> {
    journal
        .posted
        .iter()
        .filter(|entry| known_by(entry, &asked.known_by))
        .filter(|entry| asked.effective.holds(&entry.effective))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal_read::journal_reader::from_rows;
    use crate::temporal::financial_window::FinancialWindow;
    use serde_json::json;

    #[test]
    fn an_entry_dated_back_is_not_seen_before_it_was_recorded() {
        let rows = [
            json!({"id": "late", "status": "posted", "entry_date": "2026-03-10", "created_at": "2026-05-02T09:00:00Z", "lines": []}),
        ];
        let journal = from_rows("b", &rows).unwrap();
        let march = FinancialWindow {
            from: "2026-03-01".into(),
            until: "2026-04-01".into(),
        };
        let in_april = TemporalRequest {
            effective: march.clone(),
            known_by: "2026-04-30T23:59:59Z".into(),
        };
        let in_june = TemporalRequest {
            effective: march,
            known_by: "2026-06-01T00:00:00Z".into(),
        };
        assert_eq!(visible(&journal, &in_april).count(), 0);
        assert_eq!(visible(&journal, &in_june).count(), 1);
    }
}
