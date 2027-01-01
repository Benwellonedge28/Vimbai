//! What was checked, by id, against what was asked. A count is not coverage.

use crate::foundation::completeness::CoverageReport;

pub fn of(asked: &[&str], checked: &[&str]) -> CoverageReport {
    CoverageReport::compare(Some(asked), checked)
}
