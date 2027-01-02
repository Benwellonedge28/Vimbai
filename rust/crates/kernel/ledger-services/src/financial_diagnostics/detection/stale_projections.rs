//! Kept figures that trail the journal or disagree with it.

use crate::financial_diagnostics::diagnostic_result::FamilyOutcome;
use crate::financial_diagnostics::finding::Finding;
use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::checks::projection_integrity::check;
use crate::financial_integrity::evidence::Evidence;

pub fn detect(evidence: &Evidence) -> FamilyOutcome {
    match check(evidence) {
        Status::Fail(problems) => FamilyOutcome::Ran(
            problems
                .into_iter()
                .map(|problem| Finding::seen("stale_projections", vec![], problem))
                .collect(),
        ),
        Status::Indeterminate(why) => FamilyOutcome::Unavailable(why),
        _ => FamilyOutcome::Ran(Vec::new()),
    }
}
