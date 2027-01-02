//! An entry's lines with their positions and accounts. A line the entry declares and the store did not give marks the entry
//! incomplete; it is not read as a line of nothing.

use crate::foundation::completeness::Completeness;
use crate::journal_read::completeness::of_lines;
use crate::journal_read::journal_reader::{JournalRecord, LineRecord};

pub fn lines(
    entry: &JournalRecord,
    visible: impl Fn(&str) -> bool,
) -> (Vec<&LineRecord>, Completeness) {
    let shown: Vec<&LineRecord> = entry
        .lines
        .iter()
        .filter(|line| visible(&line.account))
        .collect();
    let coverage = if shown.len() < entry.lines.len() {
        Completeness::Partial
    } else {
        of_lines(entry)
    };
    (shown, coverage)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal_read::journal_reader::from_rows;
    use serde_json::json;

    #[test]
    fn a_declared_line_that_is_not_there_makes_the_entry_incomplete() {
        let rows = [json!({"id": "e", "status": "posted", "line_count": 3,
            "lines": [{"account_number": "1", "debit": "1", "credit": "0"}, {"account_number": "2", "debit": "0", "credit": "1"}]})];
        let journal = from_rows("b", &rows).unwrap();
        let (shown, coverage) = lines(&journal.posted[0], |_| true);
        assert_eq!(shown.len(), 2);
        assert_eq!(coverage, Completeness::Partial);
    }
}
