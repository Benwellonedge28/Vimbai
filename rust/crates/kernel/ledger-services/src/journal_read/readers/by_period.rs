//! Entries of a period, read as the calendar that names it defines it: a period is the days its calendar gives, never a label.

use crate::journal_read::journal_reader::JournalRecord;
use crate::journal_read::readers::by_effective_date::effective;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Period {
    pub calendar: String,
    pub label: String,
    pub first: String,
    pub last: String,
}

pub fn in_period<'a>(entries: &'a [JournalRecord], period: &Period) -> Vec<&'a JournalRecord> {
    effective(entries, &period.first, &period.last, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal_read::journal_reader::from_rows;
    use serde_json::json;

    #[test]
    fn march_of_two_calendars_is_two_periods() {
        let rows = [
            json!({"id": "e", "status": "posted", "entry_date": "2026-03-30", "created_at": "1", "lines": []}),
        ];
        let journal = from_rows("b", &rows).unwrap();
        let calendar = Period {
            calendar: "C1".into(),
            label: "March".into(),
            first: "2026-03-01".into(),
            last: "2026-03-31".into(),
        };
        let fiscal = Period {
            calendar: "C2".into(),
            label: "March".into(),
            first: "2026-02-22".into(),
            last: "2026-03-28".into(),
        };
        assert_eq!(in_period(&journal.posted, &calendar).len(), 1);
        assert!(in_period(&journal.posted, &fiscal).is_empty());
    }
}
