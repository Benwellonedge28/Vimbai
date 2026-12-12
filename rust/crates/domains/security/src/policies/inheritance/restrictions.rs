//! Apply the existing role gate as an additional restriction on an authorised operation.

use vimbai_rbac::Decision;

use crate::evaluation::BookRule;

pub(crate) fn denies(rule: &BookRule, role: &Decision) -> bool {
    rule.deny
        || (!rule.any_of_roles.is_empty()
            && !role
                .roles
                .iter()
                .any(|role| rule.any_of_roles.contains(role)))
}

/// Expose time transitions from all evaluated layers to the existing commit fence.
pub(crate) fn transition_micros(rule: &BookRule) -> impl Iterator<Item = i64> {
    [rule.valid_from_seconds, rule.expires_at_seconds]
        .into_iter()
        .flatten()
        .filter_map(|seconds| seconds.checked_mul(1_000_000))
}
