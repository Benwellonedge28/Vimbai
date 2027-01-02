#![forbid(unsafe_code)]
//! An incremental backup over 100 records with 5 changed: exactly those 5 are found before anything is timed.

mod support;

use std::collections::BTreeMap;

use vimbai_books::backup::differential::difference::between;

fn main() {
    let base: BTreeMap<String, String> = (1..=100)
        .map(|n| (format!("r{n}"), "v1".to_string()))
        .collect();
    let mut now = base.clone();
    for n in [3, 17, 42, 64, 99] {
        now.insert(format!("r{n}"), "v2".into());
    }
    let changed = between(&base, &now).changed;
    assert_eq!(changed.len(), 5);
    assert_eq!(base.len() - changed.len(), 95);
    support::time("find 5 changes in 100", 5_000, || between(&base, &now));
}
