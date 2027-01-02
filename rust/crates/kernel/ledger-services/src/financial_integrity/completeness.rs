//! Whether the entries read are the entries expected, by id: missing and unexpected ones named, and unknown when nothing says what to
//! expect.

use crate::foundation::completeness::CoverageReport;
use crate::journal_read::journal_reader::Journal;

pub fn of_entries(journal: &Journal, expected: Option<&[String]>) -> CoverageReport {
    let read: Vec<&str> = journal
        .posted
        .iter()
        .map(|entry| entry.reference.id.as_str())
        .collect();
    let expected: Option<Vec<&str>> = expected.map(|ids| ids.iter().map(String::as_str).collect());
    CoverageReport::compare(expected.as_deref(), &read)
}
