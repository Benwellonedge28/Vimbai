//! Whether a read covered every entry and line it was asked for. A subset that reads well is still a subset.

use crate::foundation::completeness::{Completeness, CoverageReport};
use crate::journal_read::journal_reader::JournalRecord;

pub fn of_entries(expected: Option<&[&str]>, read: &[JournalRecord]) -> CoverageReport {
    let ids: Vec<&str> = read.iter().map(|one| one.reference.id.as_str()).collect();
    CoverageReport::compare(expected, &ids)
}

/// An entry's own lines: complete when it declares none or all it declares are here.
pub fn of_lines(entry: &JournalRecord) -> Completeness {
    match entry.declared_lines {
        Some(declared) if declared as usize != entry.lines.len() => Completeness::Partial,
        _ => Completeness::Complete,
    }
}
