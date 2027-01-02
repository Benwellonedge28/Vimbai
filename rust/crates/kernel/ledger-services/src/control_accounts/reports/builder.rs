//! A report is built only when the members and the amounts were read under the same relationship edition; equal totals do not make
//! up for a mismatch.

use crate::control_accounts::reconciliation_result::ReconciliationResult;
use crate::control_accounts::reference::ControlRef;
use crate::control_accounts::reports::report::Report;
use crate::foundation::ServiceError;

pub fn build(
    id: &str,
    control: ControlRef,
    cut: u64,
    editions: (u64, u64),
    result: ReconciliationResult,
    open_breaks: Vec<String>,
) -> Result<Report, ServiceError> {
    let (members_edition, amounts_edition) = editions;
    if members_edition != amounts_edition {
        return Err(ServiceError::IncompatibleCut);
    }
    Ok(Report {
        id: id.to_owned(),
        control,
        cut,
        relationship_edition: members_edition,
        result,
        open_breaks,
    })
}
