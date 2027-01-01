//! A run summed up: how many checks passed, failed and said nothing, each count out of the checks planned.

use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::result::IntegrityResult;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    pub passed: usize,
    pub failed: usize,
    pub said_nothing: usize,
    pub of: usize,
}

pub fn of(result: &IntegrityResult) -> Summary {
    let count = |want: fn(&Status) -> bool| {
        result
            .outcomes
            .values()
            .filter(|status| want(status))
            .count()
    };
    Summary {
        passed: count(Status::passed),
        failed: count(|status| matches!(status, Status::Fail(_))),
        said_nothing: count(|status| {
            matches!(
                status,
                Status::Indeterminate(_) | Status::NotRun(_) | Status::Cancelled
            )
        }),
        of: result.outcomes.len(),
    }
}
