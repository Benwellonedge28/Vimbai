//! Commit to the scoped redacted preview for separately retained review evidence.

use vimbai_common::hash::sha256_hex;

use crate::policies::simulation::reports::ComparisonReport;

pub(crate) fn fingerprint(report: &ComparisonReport) -> Result<String, serde_json::Error> {
    serde_json::to_vec(&("vimbai.policy-risk-preview.v1", report))
        .map(|canonical| sha256_hex(&canonical))
}
