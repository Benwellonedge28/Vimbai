//! A change made after baseline B1 and before B2 is in a differential against B1; the baseline is not quietly switched
//! to B2.

use std::collections::BTreeMap;

use vimbai_books::backup::differential::base_snapshot::baseline;
use vimbai_books::backup::differential::difference::between;

#[test]
fn the_chosen_baseline_keeps_the_change() {
    let b1: BTreeMap<String, String> = [("a".into(), "1".into())].into();
    let b2: BTreeMap<String, String> = [("a".into(), "1".into()), ("r".into(), "1".into())].into();
    let now = b2.clone();
    assert_eq!(baseline("B1", "B2"), "B1");
    assert_eq!(between(&b1, &now).added, ["r"]);
    assert!(between(&b2, &now).added.is_empty());
}
