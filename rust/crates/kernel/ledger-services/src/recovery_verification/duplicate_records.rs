//! Entries the copy holds more than once.

use std::collections::BTreeMap;

use crate::journal_read::journal_reader::Journal;

pub fn duplicated(restored: &Journal) -> Vec<String> {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for entry in &restored.posted {
        *counts.entry(entry.reference.id.as_str()).or_default() += 1;
    }
    counts
        .into_iter()
        .filter(|(_, count)| *count > 1)
        .map(|(id, _)| id.to_owned())
        .collect()
}
