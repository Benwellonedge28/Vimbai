//! A full backup that leaves out a declared component is incomplete, even when the ledger rows are all there and the
//! missing component is empty.

use std::collections::BTreeMap;

use vimbai_books::backup::full::creation::create;

use crate::support::*;

#[test]
fn an_empty_component_still_has_to_be_covered() {
    let ledger =
        vimbai_books::container::serialization::records::write(&journal("b", "u", 2)).unwrap();
    let available: BTreeMap<String, Vec<u8>> = [("ledger".to_string(), ledger)].into();
    assert_eq!(
        create(&["ledger", "inventory"], &available, 1)["complete"],
        false
    );
    let mut with_empty = available.clone();
    with_empty.insert("inventory".into(), Vec::new());
    assert_eq!(
        create(&["ledger", "inventory"], &with_empty, 1)["complete"],
        true
    );
}
