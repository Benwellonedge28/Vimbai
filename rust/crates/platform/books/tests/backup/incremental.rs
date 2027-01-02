//! An incremental backup that saw the catalogue unchanged and could not see the documents says exactly that: the
//! catalogue has no changes, the documents are unknown.

use vimbai_books::backup::incremental::change_inventory::{inventory, Coverage};

#[test]
fn unchanged_and_unknown_are_different() {
    assert_eq!(inventory(true, vec![], vec![]), Coverage::NoChanges);
    assert_eq!(inventory(false, vec![], vec![]), Coverage::Unknown);
}
