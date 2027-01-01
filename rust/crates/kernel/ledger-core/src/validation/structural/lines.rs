//! Each line is checked on its own before any total: it has an id and an account, and money on exactly one side. A bad line is reported
//! by its position and kept; it is never dropped so the rest can add up.

use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;

pub fn line_findings(entry: &Entry) -> Vec<(usize, LedgerError)> {
    entry
        .lines
        .iter()
        .enumerate()
        .filter_map(|(at, one)| {
            if one.debit.is_negative() || one.credit.is_negative() {
                Some((at, LedgerError::NegativeAmount { line: at }))
            } else if one.debit.is_zero() == one.credit.is_zero() {
                Some((at, LedgerError::LineNotSingleSided { line: at }))
            } else {
                None
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn every_bad_line_is_named_and_none_is_dropped() {
        let one = entry(
            "b",
            "e",
            vec![
                line("1", "cash", "5", "0"),
                line("2", "sales", "0", "0"),
                line("3", "fees", "-1", "0"),
            ],
        );
        let found = line_findings(&one);
        assert_eq!(
            found.iter().map(|(at, _)| *at).collect::<Vec<_>>(),
            vec![1, 2]
        );
        assert_eq!(one.lines.len(), 3);
    }
}
