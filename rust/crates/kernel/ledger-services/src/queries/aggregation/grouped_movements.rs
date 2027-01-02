//! Rows grouped by a key, each line counted once.

use std::collections::{BTreeMap, BTreeSet};

use crate::queries::result::Row;

pub fn grouped(rows: &[Row], key: impl Fn(&Row) -> String) -> BTreeMap<String, Vec<&Row>> {
    let mut seen = BTreeSet::new();
    let mut found: BTreeMap<String, Vec<&Row>> = BTreeMap::new();
    for row in rows {
        if seen.insert(row.key()) {
            found.entry(key(row)).or_default().push(row);
        }
    }
    found
}
