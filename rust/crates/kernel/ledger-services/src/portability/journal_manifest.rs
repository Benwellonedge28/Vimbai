//! The entries in a package by id, with how many lines each holds.

use crate::journal_read::journal_reader::Journal;

pub fn of(journal: &Journal) -> Vec<(String, usize)> {
    journal
        .posted
        .iter()
        .map(|entry| (entry.reference.id.clone(), entry.lines.len()))
        .collect()
}
