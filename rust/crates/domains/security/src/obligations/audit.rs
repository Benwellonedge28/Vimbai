//! Bind acknowledged warnings to the exact protected manual journal command.

use serde_json::{json, Value};
use vimbai_common::hash::sha256_hex;
use vimbai_store::{read::refused, StoreError};

use crate::{
    concurrency_security::policy_epoch::PolicyEpoch, context::builder::SecurityContext,
    evaluation::ProtectedRequest, policies::registry::StoredAuthority,
};

pub(crate) const WARNING_ACKNOWLEDGEMENT_FIELD: &str = "security_warning_acknowledgement";
pub const WARNING_CHALLENGE_CODE: &str = "security.journal.warning_acknowledgement_required";

pub(crate) fn require(
    context: &SecurityContext,
    authority: &StoredAuthority,
    request: &ProtectedRequest<'_>,
    operation_key: &str,
) -> Result<String, StoreError> {
    let mut command: Value = serde_json::from_slice(request.canonical_command)
        .map_err(|_| refused("security.journal.invalid_warning_command"))?;
    let supplied = command
        .as_object_mut()
        .ok_or_else(|| refused("security.journal.invalid_warning_command"))?
        .remove(WARNING_ACKNOWLEDGEMENT_FIELD);
    command.sort_all_objects();
    let canonical = serde_json::to_vec(&command)
        .map_err(|_| refused("security.journal.invalid_warning_command"))?;
    let epoch = PolicyEpoch::admit(context, authority)?;
    let material = json!([
        "vimbai.journal-warning.v1",
        context.scope().book_id,
        context.organisation().id(),
        context.actor().id(),
        request.permission.as_string(),
        request.resource.id(),
        epoch.revision,
        epoch.envelope,
        sha256_hex(operation_key.as_bytes()),
        sha256_hex(&canonical),
    ]);
    let challenge = sha256_hex(material.to_string().as_bytes());
    if supplied.as_ref().and_then(Value::as_str) != Some(challenge.as_str()) {
        return Err(refused(&format!("{WARNING_CHALLENGE_CODE}:{challenge}")));
    }
    Ok(sha256_hex(challenge.as_bytes()))
}

/// Extract the one public challenge issued for an authenticated manual posting.
pub fn warning_challenge(message: &str) -> Option<&str> {
    let challenge = message
        .strip_prefix(WARNING_CHALLENGE_CODE)?
        .strip_prefix(':')?;
    if challenge.len() != 64
        || !challenge
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return None;
    }
    Some(challenge)
}
