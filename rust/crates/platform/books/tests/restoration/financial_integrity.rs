//! Two snapshots that both total USD 100 but hold a different expense are not the same; balances are untouched by the
//! comparison.

use std::collections::BTreeMap;

use vimbai_books::snapshots::consistency::consistent;

#[test]
fn equal_totals_with_a_different_expense_are_not_equivalent() {
    let one: BTreeMap<String, Vec<u8>> = [(
        "ledger".to_string(),
        br#"{"id":"exp-1","amount":"100.00"}"#.to_vec(),
    )]
    .into();
    let two: BTreeMap<String, Vec<u8>> = [(
        "ledger".to_string(),
        br#"{"id":"exp-2","amount":"100.00"}"#.to_vec(),
    )]
    .into();
    assert!(!consistent(&["ledger"], &one, &two));
}
