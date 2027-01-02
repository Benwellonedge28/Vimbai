//! Data exchange across the public face: exact amounts come back exactly, a debit and a credit stay apart, and an import with a field the
//! ledger does not know is held back.

#![forbid(unsafe_code)]

mod support;

use std::collections::BTreeMap;

use support::fixtures::{line, sale};
use vimbai_ledger_core::interoperability::import_validation::inspect;
use vimbai_ledger_core::interoperability::journal_representation::represent;

#[test]
fn exact_amounts_and_sides_survive_and_an_unknown_field_holds_an_import_back() {
    let mut entry = sale("b", "e1", "op-1", "10");
    entry.lines = vec![
        line("1", "cash", "10.000001", "0"),
        line("2", "sales", "0", "10.000001"),
    ];
    let written = represent(&entry);
    assert_eq!(written["lines"][0]["amount"], "10.000001");
    assert_eq!(written["lines"][0]["side"], "debit");
    assert_eq!(written["lines"][1]["side"], "credit");
    let inspected = inspect(&["amount", "format-v9"], &["amount"], &BTreeMap::new());
    assert!(!inspected.ready);
}
