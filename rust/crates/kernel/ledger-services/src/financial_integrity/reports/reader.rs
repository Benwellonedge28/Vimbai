//! Reports read back for the caller's Book only, exactly as they were made.

use crate::financial_integrity::reports::report::Report;
use crate::foundation::{ServiceError, ServiceScope};

pub fn of_book<'a>(
    scope: &ServiceScope,
    reports: &'a [Report],
) -> Result<Vec<&'a Report>, ServiceError> {
    Ok(reports
        .iter()
        .filter(|report| report.book == scope.book.as_str())
        .collect())
}
