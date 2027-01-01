//! Whether a manifest holds every piece required, by id. Equal counts with different ids are not complete.

use crate::financial_evidence::evidence_manifest::Manifest;
use crate::foundation::completeness::CoverageReport;

pub fn of(manifest: &Manifest, required: &[&str]) -> CoverageReport {
    CoverageReport::compare(Some(required), &manifest.ids())
}
