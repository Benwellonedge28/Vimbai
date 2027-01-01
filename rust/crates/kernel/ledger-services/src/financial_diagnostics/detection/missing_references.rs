//! Lines posted to accounts the chart does not hold.

use crate::financial_diagnostics::diagnostic_result::FamilyOutcome;
use crate::financial_diagnostics::finding::Finding;
use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::checks::reference_integrity::check;
use crate::financial_integrity::evidence::Evidence;

pub fn detect(evidence: &Evidence) -> FamilyOutcome {
    if evidence.chart.is_empty() {
        return FamilyOutcome::Unavailable("the chart was not read".into());
    }
    match check(evidence) {
        Status::Fail(problems) => FamilyOutcome::Ran(
            problems
                .into_iter()
                .map(|problem| Finding::seen("missing_references", vec![], problem))
                .collect(),
        ),
        _ => FamilyOutcome::Ran(Vec::new()),
    }
}
