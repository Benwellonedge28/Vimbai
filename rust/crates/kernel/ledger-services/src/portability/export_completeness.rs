//! Which of the entries that had to be in the package are, and which were withheld or lost. A partial package is not restorable.

use crate::foundation::completeness::CoverageReport;
use crate::portability::financial_manifest::FinancialManifest;

pub fn of(manifest: &FinancialManifest, required: &[&str]) -> CoverageReport {
    let held: Vec<&str> = manifest.entries.iter().map(|(id, _)| id.as_str()).collect();
    CoverageReport::compare(Some(required), &held)
}
