//! Journals across the public face: an entry missing an expected line is incomplete even when its totals still agree.

#![forbid(unsafe_code)]

mod support;

use std::collections::BTreeSet;

use support::fixtures::{line, sale};
use vimbai_ledger_core::validation::completeness::completeness;

#[test]
fn a_missing_line_is_found_though_the_totals_agree() {
    let mut entry = sale("b", "e1", "op-1", "10");
    entry.lines = vec![line("1", "cash", "10", "0"), line("2", "sales", "0", "10")];
    let expected: BTreeSet<String> = ["1", "2", "3"]
        .iter()
        .map(|one| (*one).to_owned())
        .collect();
    let found = completeness(&entry, &expected);
    assert!(found.figures_agree);
    assert_eq!(found.missing_lines, vec!["3".to_owned()]);
}
