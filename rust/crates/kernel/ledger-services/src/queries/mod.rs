//! Questions asked of the posted journal: which lines, filtered how, in what order, totalled how, a page or a batch at a time. A query
//! only reads, and its answer says the cut it was read at and how much of what was asked it covered.

pub mod aggregation;
pub mod completeness;
pub mod consistency;
pub mod filters;
pub mod pagination;
pub mod query_plan;
pub mod request;
pub mod result;
pub mod scope;
pub mod streaming;

pub use request::QueryRequest;
pub use result::{QueryResult, Row};

use crate::journal_read::journal_reader::Journal;

/// Run a request over a journal: the plan's filters, then its order.
pub fn run(journal: &Journal, request: &QueryRequest, cut: u64) -> QueryResult {
    let plan = query_plan::plan(request);
    let mut rows: Vec<Row> = journal
        .posted
        .iter()
        .flat_map(|entry| entry.lines.iter().map(move |line| Row::of(entry, line)))
        .filter(|row| plan.filters.iter().all(|filter| filter.keeps(row)))
        .collect();
    rows.sort_by_key(Row::key);
    QueryResult {
        cut,
        rows,
        coverage: crate::foundation::completeness::Completeness::Complete,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal_read::journal_reader::from_rows;
    use crate::queries::filters::Filter;
    use serde_json::json;

    #[test]
    fn lines_are_filtered_by_account_and_date_and_come_back_in_order() {
        let entry = |id: &str, day: &str| {
            json!({"id": id, "status": "posted", "entry_date": day, "lines": [
            {"account_number": "1000", "debit": "5", "credit": "0", "line_no": 1},
            {"account_number": "4000", "debit": "0", "credit": "5", "line_no": 2}]})
        };
        let journal = from_rows(
            "b",
            &[
                entry("e2", "2026-03-05"),
                entry("e1", "2026-03-01"),
                entry("e3", "2026-04-01"),
            ],
        )
        .unwrap();
        let request = QueryRequest::new(vec![
            Filter::Accounts(vec!["1000".into()]),
            Filter::Dates {
                from: "2026-03-01".into(),
                until: "2026-04-01".into(),
            },
        ]);
        let found = run(&journal, &request, 7);
        assert_eq!(
            found
                .rows
                .iter()
                .map(|row| row.entry.as_str())
                .collect::<Vec<_>>(),
            ["e1", "e2"]
        );
        assert_eq!(found.cut, 7);
    }
}
