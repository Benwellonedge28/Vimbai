//! Reports read back newest first, a page at a time from the last id seen, each exactly as it was made.

use crate::control_accounts::reports::report::Report;

pub fn after<'a>(reports: &'a [Report], last: Option<&str>, size: usize) -> Vec<&'a Report> {
    let start = last
        .and_then(|id| reports.iter().position(|report| report.id == id))
        .map_or(0, |at| at + 1);
    reports.iter().skip(start).take(size).collect()
}
