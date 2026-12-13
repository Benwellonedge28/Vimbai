//! Restriction applicability uses the operation selected by the executor.

use crate::{evaluation::BookRule, policies::inheritance::resource};

pub(in crate::evaluation) fn applies(
    rule: &BookRule,
    resource_type: &str,
    resource_id: &str,
    action: &str,
) -> bool {
    rule.resource_type == resource_type
        && rule.action.as_deref().is_none_or(|name| name == action)
        && resource::matches_target(rule.resource_id.as_deref(), resource_id)
}
