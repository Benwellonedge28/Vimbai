//! Which checks ran over the evidence and which did not, so no report claims more than was looked at.

use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::result::IntegrityResult;

pub fn ran(result: &IntegrityResult) -> (Vec<&'static str>, Vec<&'static str>) {
    let (done, not): (Vec<_>, Vec<_>) = result
        .outcomes
        .iter()
        .partition(|(_, status)| matches!(status, Status::Pass | Status::Fail(_)));
    (
        done.into_iter().map(|(check, _)| check.word()).collect(),
        not.into_iter().map(|(check, _)| check.word()).collect(),
    )
}
