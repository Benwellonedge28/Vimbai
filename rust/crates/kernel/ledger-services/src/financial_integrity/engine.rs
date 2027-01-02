//! Running a request over one set of evidence: checks in the planned order, a check whose prerequisite did not pass left not run, and
//! the financial rules left to the ledger kernel.

use std::collections::BTreeMap;

use crate::financial_integrity::assurance::achieved;
use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::checks;
use crate::financial_integrity::evidence::Evidence;
use crate::financial_integrity::execution::plan::plan;
use crate::financial_integrity::execution::runner::run_plan;
use crate::financial_integrity::findings::finding::Finding;
use crate::financial_integrity::request::IntegrityRequest;
use crate::financial_integrity::result::IntegrityResult;

pub fn run(request: &IntegrityRequest, evidence: &Evidence, run_id: &str) -> IntegrityResult {
    if let Err(error) = request.scope.holds(evidence.scope.book.as_str()) {
        let outcomes: BTreeMap<_, _> = request
            .checks
            .iter()
            .map(|check| (*check, Status::NotRun(error.to_string())))
            .collect();
        return IntegrityResult {
            outcomes,
            requested: request.grade,
            achieved: crate::foundation::results::Grade::Unknown,
            findings: Vec::new(),
        };
    }
    let order = plan(&request.checks);
    let outcomes = run_plan(&order, |check| checks::run(check, evidence), || false);
    let findings = outcomes
        .iter()
        .filter_map(|(check, status)| match status {
            Status::Fail(problems) => Some(
                problems
                    .iter()
                    .map(|problem| Finding::of(run_id, *check, problem))
                    .collect::<Vec<_>>(),
            ),
            _ => None,
        })
        .flatten()
        .collect();
    let achieved = achieved(&outcomes, request.scope.whole_book());
    IntegrityResult {
        outcomes,
        requested: request.grade,
        achieved,
        findings,
    }
}
