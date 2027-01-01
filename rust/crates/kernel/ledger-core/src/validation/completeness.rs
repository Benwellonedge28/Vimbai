//! Two things are judged apart: whether an entry's figures agree, and whether every line it should have is there. Agreeing figures over
//! an incomplete entry are reported as both.

use std::collections::BTreeSet;

use crate::model::entry::Entry;

#[derive(Debug, PartialEq, Eq)]
pub struct Completeness {
    pub figures_agree: bool,
    pub missing_lines: Vec<String>,
}

pub fn completeness(entry: &Entry, expected_lines: &BTreeSet<String>) -> Completeness {
    let held: BTreeSet<String> = entry.lines.iter().map(|one| one.id.to_string()).collect();
    Completeness {
        figures_agree: crate::invariants::double_entry::balance::check(entry).is_ok(),
        missing_lines: expected_lines.difference(&held).cloned().collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn equal_totals_with_a_line_missing_report_both_facts() {
        let one = entry(
            "b",
            "e",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let expected = BTreeSet::from(["1".to_owned(), "2".to_owned(), "3".to_owned()]);
        assert_eq!(
            completeness(&one, &expected),
            Completeness {
                figures_agree: true,
                missing_lines: vec!["3".into()]
            }
        );
    }
}
