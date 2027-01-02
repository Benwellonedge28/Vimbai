//! A backup that declares three parts and shows two is incomplete; nothing from it is approved for restore.

use std::collections::BTreeSet;

use vimbai_books::restoration::validation::completeness::complete;
use vimbai_books::verification::completeness_verification::check;

#[test]
fn two_of_three_parts_is_incomplete() {
    let named: BTreeSet<String> = ["ledger".into(), "documents".into(), "settings".into()].into();
    let seen: BTreeSet<String> = ["ledger".into(), "documents".into()].into();
    assert!(!complete(&named, &seen));
    assert_eq!(check(&named, &seen).detail, "Missing: settings.");
}
