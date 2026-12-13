//! MFA policy comparison against a synthetic simulation value.

use serde_json::Value;
use vimbai_store::read::flag;

pub(super) fn meets_mfa_requirement(policy: &Value, simulated_mfa: bool) -> bool {
    !flag(policy, "mfa_required") || simulated_mfa
}

pub(in crate::evaluation) fn has_required_factor(
    required: bool,
    context: &crate::context::builder::SecurityContext,
) -> bool {
    !required || context.has_verified_mfa()
}
