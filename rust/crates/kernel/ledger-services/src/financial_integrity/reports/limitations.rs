//! Why a check said nothing: the evidence it lacked, a prerequisite that failed, or a cancelled run, in words a reader can act on.

use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::result::IntegrityResult;

pub fn of(result: &IntegrityResult) -> Vec<(&'static str, String)> {
    result
        .outcomes
        .iter()
        .filter_map(|(check, status)| match status {
            Status::Indeterminate(why) | Status::NotRun(why) => Some((check.word(), why.clone())),
            Status::Cancelled => Some((check.word(), "the run was cancelled".into())),
            _ => None,
        })
        .collect()
}
