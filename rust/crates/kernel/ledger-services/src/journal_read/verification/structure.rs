//! The shape an entry must have to be read as one: an id, a day, at least two lines, each line one-sided. The rule is the ledger
//! kernel's; this only reports what it finds, and a header whose lines are missing is a header and an incomplete structure.

use crate::foundation::completeness::Completeness;
use crate::journal_read::completeness::of_lines;
use crate::journal_read::journal_reader::JournalRecord;

pub fn problems(entry: &JournalRecord) -> Vec<String> {
    let mut found = Vec::new();
    if entry.reference.id.is_empty() {
        found.push("an entry with no id".to_owned());
    }
    if of_lines(entry) == Completeness::Partial {
        found.push(format!(
            "entry {} declares lines it does not hold",
            entry.reference.id
        ));
    }
    let lines: Vec<(vimbai_common::Money, vimbai_common::Money)> = entry
        .lines
        .iter()
        .map(|line| (line.debit.clone(), line.credit.clone()))
        .collect();
    let report = vimbai_ledger_core::validate_money_lines(&lines);
    if !report.valid {
        found.push(format!(
            "entry {} is not a valid double entry: {:?}",
            entry.reference.id, report.errors
        ));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal_read::journal_reader::from_rows;
    use serde_json::json;

    #[test]
    fn a_header_with_a_line_missing_is_reported_incomplete() {
        let rows = [
            json!({"id": "H", "status": "posted", "line_count": 2, "lines": [{"account_number": "1", "debit": "1", "credit": "0"}]}),
        ];
        let journal = from_rows("b", &rows).unwrap();
        let found = problems(&journal.posted[0]);
        assert!(found.iter().any(|one| one.contains("declares lines")));
        assert!(found
            .iter()
            .any(|one| one.contains("not a valid double entry")));
    }
}
