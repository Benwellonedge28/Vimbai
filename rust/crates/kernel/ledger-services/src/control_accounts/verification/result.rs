//! A reconciliation is called reconciled only with its relationship checked, both sides evidenced, and the result reconciled.

use crate::control_accounts::reconciliation_result::{ReconciliationResult, Standing};

pub fn qualified(
    result: &ReconciliationResult,
    relationship_checked: bool,
    evidenced: bool,
) -> bool {
    relationship_checked
        && evidenced
        && matches!(
            result.standing,
            Standing::Reconciled | Standing::WithinTolerance
        )
}
