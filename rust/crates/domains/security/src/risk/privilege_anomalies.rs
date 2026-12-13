//! Flag expanded access to protected period and device administration.

use vimbai_rbac::Permission;

use super::{policy_binding::Change, Indicator};

pub(super) fn find(change: &Change<'_>, permission: &Permission) -> Option<Indicator> {
    let privileged = matches!(
        (permission.resource.as_str(), permission.action.as_str()),
        ("sync-device", "quarantine") | ("period", "close" | "reopen")
    );
    (change.newly_permitted() && privileged).then_some(Indicator::PrivilegedAccessExpanded)
}
