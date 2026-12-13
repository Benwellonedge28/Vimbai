//! The existing v1 approval format hashes the JSON projection of a policy.

use serde_json::Value;

pub(super) fn approval_policy_payload(published_policy: &Value) -> String {
    published_policy.to_string()
}
