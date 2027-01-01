//! One account's statement: its opening before the window, each line in it with a running balance, and its closing, all at one cut.

use vimbai_common::Money;

use crate::journal_read::journal_reader::Journal;
use crate::queries::filters::Filter;
use crate::queries::{run, QueryRequest};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Statement {
    pub opening: Money,
    pub lines: Vec<(String, String, Money, Money)>,
    pub closing: Money,
}

pub fn statement(journal: &Journal, account: &str, from: &str, until: &str, cut: u64) -> Statement {
    let before = run(
        journal,
        &QueryRequest::new(vec![
            Filter::Accounts(vec![account.into()]),
            Filter::Dates {
                from: String::new(),
                until: from.into(),
            },
        ]),
        cut,
    );
    let inside = run(
        journal,
        &QueryRequest::new(vec![
            Filter::Accounts(vec![account.into()]),
            Filter::Dates {
                from: from.into(),
                until: until.into(),
            },
        ]),
        cut,
    );
    let opening = before
        .rows
        .iter()
        .fold(Money::zero(), |held, row| held.plus(&row.net()));
    let mut running = opening.clone();
    let lines = inside
        .rows
        .iter()
        .map(|row| {
            running = running.plus(&row.net());
            (
                row.day.clone(),
                row.entry.clone(),
                row.net(),
                running.clone(),
            )
        })
        .collect();
    Statement {
        opening,
        lines,
        closing: running,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal_read::journal_reader::from_rows;
    use serde_json::json;

    #[test]
    fn the_opening_carries_into_the_running_balance() {
        let entry = |id: &str, day: &str, amount: &str| {
            json!({"id": id, "status": "posted", "entry_date": day, "lines": [
            {"account_number": "1000", "debit": amount, "credit": "0", "line_no": 1},
            {"account_number": "4000", "debit": "0", "credit": amount, "line_no": 2}]})
        };
        let journal = from_rows(
            "b",
            &[
                entry("e1", "2026-02-10", "10"),
                entry("e2", "2026-03-02", "5"),
            ],
        )
        .unwrap();
        let found = statement(&journal, "1000", "2026-03-01", "2026-04-01", 1);
        assert_eq!(found.opening, Money::parse("10").unwrap());
        assert_eq!(found.closing, Money::parse("15").unwrap());
        assert_eq!(found.lines.len(), 1);
    }
}
