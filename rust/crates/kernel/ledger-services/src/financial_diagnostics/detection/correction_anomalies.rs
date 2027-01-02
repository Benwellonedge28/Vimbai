//! Corrections that loop, name nothing, or correct one entry twice.

use crate::financial_diagnostics::diagnostic_result::FamilyOutcome;
use crate::financial_diagnostics::finding::Finding;
use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::checks::correction_integrity::check;
use crate::financial_integrity::evidence::Evidence;

pub fn detect(evidence: &Evidence) -> FamilyOutcome {
    match check(evidence) {
        Status::Fail(problems) => FamilyOutcome::Ran(
            problems
                .into_iter()
                .map(|problem| Finding::seen("correction_anomalies", vec![], problem))
                .collect(),
        ),
        Status::Indeterminate(why) => FamilyOutcome::Unavailable(why),
        _ => FamilyOutcome::Ran(Vec::new()),
    }
}
