//! A report bound to what it saw: the control account, the cut, the relationship edition, the policy, the result and the breaks open
//! at the time.

use crate::control_accounts::reconciliation_result::ReconciliationResult;
use crate::control_accounts::reference::ControlRef;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub id: String,
    pub control: ControlRef,
    pub cut: u64,
    pub relationship_edition: u64,
    pub result: ReconciliationResult,
    pub open_breaks: Vec<String>,
}
