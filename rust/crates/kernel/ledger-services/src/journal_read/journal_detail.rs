//! One entry in full: its header, its lines the caller may see, and whether that is all of them. A header without all its lines gives
//! no total.

use vimbai_common::Money;

use crate::foundation::completeness::Completeness;
use crate::journal_read::journal_reader::JournalRecord;
use crate::journal_read::line_reader::lines;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Detail {
    pub id: String,
    pub effective: String,
    pub lines: usize,
    pub coverage: Completeness,
    /// Debits and credits, only when every line is here.
    pub totals: Option<(Money, Money)>,
}

pub fn detail(entry: &JournalRecord, visible: impl Fn(&str) -> bool) -> Detail {
    let (shown, coverage) = lines(entry, visible);
    let totals = (coverage == Completeness::Complete).then(|| {
        shown
            .iter()
            .fold((Money::zero(), Money::zero()), |(d, c), line| {
                (d.plus(&line.debit), c.plus(&line.credit))
            })
    });
    Detail {
        id: entry.reference.id.clone(),
        effective: entry.effective.clone(),
        lines: shown.len(),
        coverage,
        totals,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal_read::journal_reader::from_rows;
    use serde_json::json;

    #[test]
    fn a_header_with_two_of_three_lines_has_no_total() {
        let rows = [json!({"id": "H", "status": "posted", "line_count": 3,
            "lines": [{"account_number": "1", "debit": "1", "credit": "0"}, {"account_number": "2", "debit": "0", "credit": "1"}]})];
        let journal = from_rows("b", &rows).unwrap();
        let shown = detail(&journal.posted[0], |_| true);
        assert_eq!(shown.coverage, Completeness::Partial);
        assert_eq!(shown.totals, None);
    }
}
