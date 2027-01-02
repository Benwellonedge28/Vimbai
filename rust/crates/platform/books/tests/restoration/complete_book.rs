//! Three declared components, one of them empty, and two reports back: the restore is not complete.

use std::collections::BTreeSet;

use vimbai_books::restoration::validation::completeness::complete;

#[test]
fn two_of_three_is_not_a_whole_book() {
    let named: BTreeSet<String> = ["ledger".into(), "documents".into(), "inventory".into()].into();
    assert!(!complete(
        &named,
        &["ledger".to_string(), "documents".to_string()].into()
    ));
    assert!(complete(&named, &named));
}
