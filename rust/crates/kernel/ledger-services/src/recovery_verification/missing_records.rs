//! Entries the source has and the copy lacks, by id.

use crate::journal_read::journal_reader::Journal;

pub fn missing(source: &Journal, restored: &Journal) -> Vec<String> {
    source
        .posted
        .iter()
        .filter(|entry| {
            !restored
                .posted
                .iter()
                .any(|other| other.reference.id == entry.reference.id)
        })
        .map(|entry| entry.reference.id.clone())
        .collect()
}
