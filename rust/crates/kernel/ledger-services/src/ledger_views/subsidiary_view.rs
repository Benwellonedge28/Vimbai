//! A subsidiary ledger beside its control account, with the relationship edition and the control check.

use crate::control_accounts::reconciliation_result::ReconciliationResult;

pub struct SubsidiaryView {
    pub relationship_edition: u64,
    pub result: ReconciliationResult,
}
