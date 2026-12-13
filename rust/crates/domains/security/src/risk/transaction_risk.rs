//! Detect expanded access to financial changes and removal of approval controls.

use vimbai_rbac::Permission;
use vimbai_store::protected_reconciliation::CREATE_RECONCILIATION;

use super::{policy_binding::Change, Indicator};

pub(super) fn find(change: &Change<'_>, permission: &Permission, indicators: &mut Vec<Indicator>) {
    if change.removed_approval() {
        indicators.push(Indicator::ApprovalRemoved);
    }
    if change.newly_permitted()
        && matches!(
            (permission.resource.as_str(), permission.action.as_str()),
            ("journal", "post" | "reverse") | ("report", CREATE_RECONCILIATION)
        )
    {
        indicators.push(Indicator::FinancialMutationExpanded);
    }
}
