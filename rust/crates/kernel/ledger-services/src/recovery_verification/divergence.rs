//! Entries both hold that differ, and the first one that does.

use crate::journal_read::journal_reader::Journal;

pub fn differing(source: &Journal, restored: &Journal) -> Vec<String> {
    let mut found: Vec<String> = source
        .posted
        .iter()
        .filter(|entry| {
            restored
                .posted
                .iter()
                .any(|other| other.reference.id == entry.reference.id && other != *entry)
        })
        .map(|entry| entry.reference.id.clone())
        .collect();
    found.sort();
    found
}
