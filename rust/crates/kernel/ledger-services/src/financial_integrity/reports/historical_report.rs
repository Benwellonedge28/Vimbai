//! A later run over the same records is a new report that points to the earlier one; the earlier one is not changed.

use crate::financial_integrity::reports::report::Report;

pub fn reassess(earlier: &Report, id: &str, later: Report) -> Report {
    Report {
        id: id.to_owned(),
        reassesses: Some(earlier.id.clone()),
        ..later
    }
}
