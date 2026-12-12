//! Share the v1 archived-policy digest between receipt creation and verification.

use serde_json::Value;

use crate::cryptographic_policy::hashing_requirements;

use super::canonical_record;

pub(crate) fn previous_policy_digest(published_policy: &Value) -> String {
    hashing_requirements::signed_payload_revision(&canonical_record::approval_policy_payload(
        published_policy,
    ))
}
