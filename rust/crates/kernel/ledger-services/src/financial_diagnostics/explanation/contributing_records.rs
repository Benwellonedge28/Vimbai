//! The records behind a finding, by id only.

use crate::financial_diagnostics::finding::Finding;

pub fn of(finding: &Finding) -> &[String] {
    &finding.records
}
