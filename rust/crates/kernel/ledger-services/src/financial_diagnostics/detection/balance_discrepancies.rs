//! Entries whose debits and credits differ in a currency, with both figures.

use crate::financial_diagnostics::diagnostic_result::FamilyOutcome;
use crate::financial_diagnostics::finding::Finding;
use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::checks::journal_balance::check;
use crate::financial_integrity::evidence::Evidence;

pub fn detect(evidence: &Evidence) -> FamilyOutcome {
    match check(evidence) {
        Status::Fail(problems) => FamilyOutcome::Ran(
            problems
                .into_iter()
                .map(|problem| {
                    let entry = problem
                        .split_whitespace()
                        .nth(1)
                        .unwrap_or_default()
                        .to_owned();
                    Finding::seen("balance_discrepancies", vec![entry], problem)
                })
                .collect(),
        ),
        _ => FamilyOutcome::Ran(Vec::new()),
    }
}
